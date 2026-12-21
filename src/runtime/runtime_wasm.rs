// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-wasm.cc

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{NULL_ADDRESS, SMI_MAX_VALUE};
use crate::include::v8_maybe::just;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, make_shared, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::logging::{check, check_3, fatal, unreachable};
use crate::src::base::macros::{arraysize, round_down_usize};
use crate::src::base::memory::memory;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{AllowAllocation, SharedFlag};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::vector::{Vector, vector_of_initializer_list};
use crate::src::builtins::data_view_ops::{DataViewOp, to_string};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, DONT_ADAPT, LanguageMode, MAX_UINT32, RELEASE_STORE,
    SYSTEM_POINTER_SIZE, ShouldThrow, StoreOrigin,
};
use crate::src::common::message_template::{MessageTemplate, message_template_from_int};
use crate::src::debug::debug::DebugScope;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frames::{FirstStackOnly, FrameSummaries, StackFrame, StackFrameIterator, WasmFrame};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexManagedObjectWaitList};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, return_result_or_failure_2, throw_new_error_return_failure};
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::numbers::conversions::{number_to_int32, number_to_uint32};
use crate::src::objects::backing_store::{BackingStore, GrowMode};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_table::{BaseShape, HashTable, MAX_CAPACITY};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_fixed_array, is_js_global_proxy_heap_object, is_js_object_heap_object,
    is_js_promise, is_js_receiver, is_js_receiver_heap_object, is_wasm_array, is_wasm_struct_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::{CppGCManagedPtr, Managed};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsWasmExportedFunctionData, CastTraitsWasmImportData, Object, PropertyNormalizationMode, WriteBarrierMode,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_exception_hole_object, is_null, is_null_object, is_undefined, is_wasm_null,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{DONT_ENUM, NONE, PropertyCellType, PropertyDetails, PropertyKind};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, SeqTwoByteString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionMapJSReceiver, make_strong_union,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{HeapObjectReference, MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::{EncodingResult, UnicodeConfig, Utf16, Utf8, Utf8Variant, Wtf8};
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u32, mem_copy, mem_move};
use crate::src::utils::utils::printf;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_compiler::JSToWasmWrapperCompilationUnit;
use crate::src::wasm::module_compiler::{compile_lazy, initial_tiering_budget, tier_up_now_for_testing, trigger_tier_up};
use crate::src::wasm::module_instantiate::{
    ImportCallKind, PrecreateExternal, ResolvedWasmImport, initialize_element_segment,
};
use crate::src::wasm::stacks::{StackMemory, StackState, get_buffer_size_and_alignment_for};
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, RefTypeKind, TypeIndex, WASM_I8,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::EXTERNAL_FUNCTION;
use crate::src::wasm::wasm_engine::{get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::{
    MAX_CONFIGURE_ALL_METHODS, MAX_CONFIGURE_ALL_STATIC_PROPERTIES, V8_MAX_WASM_STRING_LITERALS, V8_MAX_WASM_TABLE_SIZE,
};
use crate::src::wasm::wasm_module::{declared_function_index, jump_table_offset, num_feedback_slots};
use crate::src::wasm::wasm_objects::{
    CONSTRUCTOR_FUNCTION_CONTEXT_LENGTH, CONSTRUCTOR_FUNCTION_CONTEXT_SLOT, METHOD_WRAPPER_CONTEXT_LENGTH,
    METHOD_WRAPPER_CONTEXT_SLOT, UnshareStringsMode, WasmArray, WasmCustomMap, WasmDispatchTable, WasmExceptionPackage,
    WasmExceptionTag, WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmImportData, WasmInstanceObject,
    WasmInternalFunction, WasmMemoryObject, WasmScript, WasmStruct, WasmSuspenderObject, WasmTableObject,
    WasmTagObject, WasmTrustedInstanceData, js_to_wasm_object, wasm_to_js_object,
};
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ARRAY_WAIT, EXPR_CALL_FUNCTION, EXPR_CALL_REF, EXPR_REF_AS_NON_NULL, EXPR_RETURN_CALL,
    EXPR_RETURN_CALL_REF, GC_PREFIX, WasmOpcode,
};
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_context_heap_object,
    src::objects::oddball_predicates::is_termination_exception_object,
    src::objects::oddball_predicates::is_undefined_object, src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_ADD,
    src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_AND, src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE,
    src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_EXCHANGE, src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_GET,
    src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_GET_S, src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_GET_U,
    src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_OR, src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_SET,
    src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_SUB, src::wasm::wasm_opcodes::EXPR_ARRAY_ATOMIC_XOR,
    src::wasm::wasm_opcodes::EXPR_PAUSE, src::wasm::wasm_opcodes::EXPR_PUBLISH,
    src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_ADD, src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_AND,
    src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE, src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_EXCHANGE,
    src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_GET, src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_GET_S,
    src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_GET_U, src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_OR,
    src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_SET, src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_SUB,
    src::wasm::wasm_opcodes::EXPR_STRUCT_ATOMIC_XOR, src::wasm::wasm_opcodes::EXPR_STRUCT_WAIT,
    src::wasm::wasm_opcodes::EXPR_WAITQUEUE_NEW, src::wasm::wasm_opcodes::EXPR_WAITQUEUE_NOTIFY,
};

/// TODO(13036): See if we can find a way to have the stack walker visit
/// tagged values being passed from Wasm to runtime functions. In the meantime,
/// disallow access to safe-looking-but-actually-unsafe stack-backed handles
/// and thereby force manual creation of safe handles (backed by HandleScope).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeArgumentsWithoutHandles {
    pub base: RuntimeArguments,
}

rt::derives!(RuntimeArgumentsWithoutHandles, base: RuntimeArguments);

impl RuntimeArgumentsWithoutHandles {
    #[inline]
    pub unsafe fn new(length: i32, arguments: Ptr<usize>) -> Self {
        Self { base: RuntimeArguments::new(length, arguments) }
    }
}

// (End of TODO(13036)-related hackery.)

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameFinder {
    pub frame_iterator: StackFrameIterator,
}

impl FrameFinder {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, skipped_frame_types: initializer_list<u32>) {
        self.frame_iterator.construct_with_thread_local_top_and_first_stack_only(
            isolate,
            isolate.thread_local_top_mut(),
            FirstStackOnly { _empty: 0 },
        );
        // We skip at least one frame.
        // DCHECK_LT(0, skipped_frame_types.size());
        for type_ in rt::values(skipped_frame_types.begin(), skipped_frame_types.end()) {
            // DCHECK_EQ(type, frame_iterator.frame()->type());
            self.frame_iterator.advance();
        }
        // Type check the frame where the iterator stopped now.
        // DCHECK_NOT_NULL(frame());
    }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<WasmFrame> { WasmFrame::cast(self.frame_iterator.frame()) }
}

pub unsafe fn throw_wasm_error(
    isolate: Ptr<Isolate>,
    message: MessageTemplate,
    args: initializer_list<DirectHandle<Object, Handle<Object>>>,
) -> TaggedObject {
    let error_obj = <DirectHandle<JSObject>>::from_handle(
        isolate.factory().new_wasm_runtime_error_with_args(message, vector_of_initializer_list(args)),
    );
    JSObject::add_property(
        isolate,
        error_obj,
        DirectHandle::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol()),
        DirectHandle::from_handle_true(isolate.factory().true_value()),
        NONE,
    );
    isolate.throw(TaggedObject::from_tagged_impl(error_obj.deref().base.base), Ptr::null(), false)
}

pub unsafe fn runtime_wasm_wasm_to_js_object(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_wasm_to_js_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_wasm_to_js_object_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(0), isolate);
    wasm_to_js_object(isolate, value, UnshareStringsMode::UnshareStrings).deref_object()
}

/// Identical to runtime_wasm_wasm_to_js_object, except it keeps shared strings.
pub unsafe fn runtime_wasm_extern_convert_any(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Identical to runtime_wasm_wasm_to_js_object, except it keeps shared strings.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_extern_convert_any_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_extern_convert_any_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(0), isolate);
    wasm_to_js_object(isolate, value, UnshareStringsMode::KeepSharedStrings).deref_object()
}

/// Parameters:
/// args[0]: the object, any JS value.
/// args[1]: the expected canonicalized ValueType, Smi-tagged.
/// Type checks the object against the type; if the check succeeds, returns the
/// object in its wasm representation; otherwise throws a type error.
pub unsafe fn runtime_wasm_js_to_wasm_object(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Parameters:
    // args[0]: the object, any JS value.
    // args[1]: the expected canonicalized ValueType, Smi-tagged.
    // Type checks the object against the type; if the check succeeds, returns the
    // object in its wasm representation; otherwise throws a type error.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_js_to_wasm_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_js_to_wasm_object_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(0), isolate);
    // Make sure ValueType fits properly in a Smi.
    let raw_type = args.smi_value_at(1);
    let expected = CanonicalValueType::from_raw_bit_field(raw_type as u32);
    let mut error_message = Ptr::<i8>::null();
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    let success =
        js_to_wasm_object(isolate, value, expected, error_message.p()).to_handle_direct_handle_ptr(result.p());
    let ret_: TaggedObject = if success {
        result.deref_object()
    } else {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_type_error(MessageTemplate::WasmTrapJSTypeError).deref().base.base,
            ),
            Ptr::null(),
            false,
        )
    };
    ret_
}

pub unsafe fn runtime_wasm_memory_grow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_memory_grow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_memory_grow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    // {memory_index} and {delta_pages} are checked to be positive Smis in the
    // WasmMemoryGrow builtin which calls this runtime function.
    let memory_index = args.positive_smi_value_at(1);
    let delta_pages = args.positive_smi_value_at(2);
    let memory_object = <DirectHandle<WasmMemoryObject>>::with_object(
        trusted_instance_data.memory_object(memory_index as i32),
        isolate,
    );
    let ret_ = WasmMemoryObject::grow(isolate, memory_object, delta_pages, GrowMode::GrowBy);
    // The WasmMemoryGrow builtin which calls this runtime function expects us to
    // always return a Smi.
    rt::dcheck!(!isolate.has_exception() || is_termination_exception_object(isolate.exception()));
    TaggedObject::from_tagged_impl(Smi::from_int(ret_).base)
}

/// Determines the trap message for trap handler traps by decoding the
/// instruction at the faulting bytecode position when MessageTemplate::kNone is
/// passed.
pub unsafe fn determine_trap_handler_message(isolate: Ptr<Isolate>) -> MessageTemplate {
    rt::local!(
        frame_finder =
            FrameFinder::construct(isolate, initializer_list::of(&[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK]))
    );
    let frame = frame_finder.frame();
    let pos = frame.dyn_position();
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let wire_bytes = frame.wasm_code().native_module().wire_bytes();
    let mut op = *wire_bytes.at(pos as usize) as WasmOpcode;
    let mut message = MessageTemplate::WasmTrapMemOutOfBounds;
    // Calling imported string function with null can trigger a signal.
    if op == GC_PREFIX
        || op == EXPR_REF_AS_NON_NULL
        || op == EXPR_CALL_REF
        || op == EXPR_RETURN_CALL_REF
        || op == EXPR_CALL_FUNCTION
        || op == EXPR_RETURN_CALL
    {
        message = MessageTemplate::WasmTrapNullDereference;
    } else if op == ATOMIC_PREFIX {
        op = Ptr::to(&mut rt::scoped(Decoder::new(wire_bytes, 0)).0)
            .read_prefixed_opcode_no_validation_tag(wire_bytes.begin().offset(pos as isize))
            .first;
        // shared-everything atomic instructions.
        if op as i32 >= 0xFE4F || op == EXPR_ARRAY_WAIT {
            message = MessageTemplate::WasmTrapNullDereference;
        }
        rt::dcheck!(
            (op as i32 >= 0xFE4F || op == EXPR_ARRAY_WAIT)
                == (op == EXPR_PAUSE
                    || op == EXPR_STRUCT_WAIT
                    || op == EXPR_WAITQUEUE_NOTIFY
                    || op == EXPR_WAITQUEUE_NEW
                    || op == EXPR_ARRAY_WAIT
                    || op == EXPR_PUBLISH
                    || op == EXPR_STRUCT_ATOMIC_GET
                    || op == EXPR_STRUCT_ATOMIC_GET_S
                    || op == EXPR_STRUCT_ATOMIC_GET_U
                    || op == EXPR_STRUCT_ATOMIC_SET
                    || op == EXPR_STRUCT_ATOMIC_ADD
                    || op == EXPR_STRUCT_ATOMIC_SUB
                    || op == EXPR_STRUCT_ATOMIC_AND
                    || op == EXPR_STRUCT_ATOMIC_OR
                    || op == EXPR_STRUCT_ATOMIC_XOR
                    || op == EXPR_STRUCT_ATOMIC_EXCHANGE
                    || op == EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE
                    || op == EXPR_ARRAY_ATOMIC_GET
                    || op == EXPR_ARRAY_ATOMIC_GET_S
                    || op == EXPR_ARRAY_ATOMIC_GET_U
                    || op == EXPR_ARRAY_ATOMIC_SET
                    || op == EXPR_ARRAY_ATOMIC_ADD
                    || op == EXPR_ARRAY_ATOMIC_SUB
                    || op == EXPR_ARRAY_ATOMIC_AND
                    || op == EXPR_ARRAY_ATOMIC_OR
                    || op == EXPR_ARRAY_ATOMIC_XOR
                    || op == EXPR_ARRAY_ATOMIC_EXCHANGE
                    || op == EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE)
        );
    }
    message
}

pub unsafe fn runtime_throw_wasm_error(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    check!(isolate.is_on_central_stack(), c"isolate->IsOnCentralStack()");
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let mut message = message_template_from_int(args.smi_value_at(0));
    if matches!(message, MessageTemplate::None) {
        message = determine_trap_handler_message(isolate);
    }
    throw_wasm_error(isolate, message, initializer_list::new())
}

pub unsafe fn runtime_throw_wasm_stack_overflow(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_stack_overflow_impl(args, isolate).ptr()
}

#[inline(always)]
// DCHECK_LE(0, args.length());
pub unsafe fn runtime_throw_wasm_stack_overflow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    isolate.stack_overflow()
}

pub unsafe fn runtime_wasm_throw_js_type_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_js_type_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_js_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::WasmTrapJSTypeError));
}

pub unsafe fn runtime_throw_wasm_jspi_suspend_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_jspi_suspend_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_jspi_suspend_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let mut message = MessageTemplate::WasmSuspendJSFrames;
    let suspender = isolate.isolate_data_mut().active_suspender();
    if is_undefined(suspender.resume().base) {
        // We are not within a valid "WebAssembly.promising" scope. This is either a
        // suspender created for a non-promising export call under the stress mode,
        // or the sentinel suspender representing the initial stack.
        // Throw with a more precise error message.
        message = MessageTemplate::WasmSuspendError;
    }
    let error_obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_wasm_suspend_error(message));
    isolate.throw(TaggedObject::from_tagged_impl(error_obj.deref().base.base), Ptr::null(), false)
}

pub unsafe fn runtime_throw_wasm_fx_suspend_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_fx_suspend_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_fx_suspend_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let message = MessageTemplate::WasmFXSuspendError;
    let error_obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_wasm_suspend_error(message));
    isolate.throw(TaggedObject::from_tagged_impl(error_obj.deref().base.base), Ptr::null(), false)
}

pub unsafe fn runtime_wasm_throw_range_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_range_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_range_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let message_id = message_template_from_int(args.smi_value_at(0));
    throw_new_error_return_failure!(isolate, new_range_error(message_id));
}

pub unsafe fn runtime_wasm_throw_data_view_type_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_data_view_type_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_data_view_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let message_id = message_template_from_int(args.smi_value_at(0));
    let op = DataViewOp::from_raw(isolate.error_message_param());
    let op_name = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(to_string(op), AllocationType::Young),
    );
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(1), isolate);
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_object_direct_handle_string_direct_handle(message_id, op_name, value)
    );
}

pub unsafe fn runtime_wasm_throw_data_view_detached_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_data_view_detached_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_data_view_detached_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let message_id = message_template_from_int(args.smi_value_at(0));
    let op = DataViewOp::from_raw(isolate.error_message_param());
    let op_name = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(to_string(op), AllocationType::Young),
    );
    throw_new_error_return_failure!(isolate, new_type_error_with_args_string_direct_handle(message_id, op_name));
}

pub unsafe fn runtime_wasm_throw_type_error(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_type_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let message_id = message_template_from_int(args.smi_value_at(0));
    let arg = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(1), isolate);
    if is_smi_object(arg.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(message_id));
    } else {
        throw_new_error_return_failure!(isolate, new_type_error_with_args_object_direct_handle(message_id, arg));
    }
}

pub unsafe fn runtime_wasm_throw(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_impl(args: RuntimeArgumentsWithoutHandles, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(2));
    let context = <Tagged<Context>>::from_tagged(trusted_instance_data.native_context());
    isolate.set_context(context);
    let tag = <DirectHandle<WasmExceptionTag>>::with_object(
        cast::<WasmExceptionTag, Object, _, Tagged<WasmExceptionTag>>(args.index(0)),
        isolate,
    );
    let values = <DirectHandle<FixedArray>>::with_object(
        cast::<FixedArray, Object, _, Tagged<FixedArray>>(args.index(1)),
        isolate,
    );
    let js_tag = cast::<WasmTagObject, JSObject, _, Tagged<WasmTagObject>>(context.wasm_js_tag());
    if tag.deref().base.base.eq(js_tag.tag().base) {
        isolate.throw(values.get(0), Ptr::null(), false)
    } else {
        let exception = WasmExceptionPackage::make_fixed_array(isolate, tag, values, MaybeDirectHandle::new());
        isolate.throw(TaggedObject::from_tagged_impl(exception.deref().base.base), Ptr::null(), false)
    }
}

pub unsafe fn runtime_wasm_re_throw(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_re_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_re_throw_impl(args: RuntimeArgumentsWithoutHandles, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    isolate.re_throw(args.index(0))
}

pub unsafe fn runtime_wasm_stack_guard(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_stack_guard_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_stack_guard_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let gap = args.positive_smi_value_at(0);
    // Check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if check.wasm_has_overflowed(gap as usize) {
        return isolate.stack_overflow();
    }
    isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect)
}

/// For loop back edges in optimized code. Avoids triggering side effects that
/// could get in the way of optimizations, and doesn't need to check for real
/// stack overflows because loops don't change the stack height.
/// Note: API interrupts for debugging purposes can execute arbitrary JS,
/// and we don't guard against that here. So for very particular (and presumably
/// very unlikely) circumstances, debugging sessions can cause crashes.
/// To properly fix that, we should implement lazy-deopt support for Wasm.
pub unsafe fn runtime_wasm_stack_guard_loop(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // For loop back edges in optimized code. Avoids triggering side effects that
    // could get in the way of optimizations, and doesn't need to check for real
    // stack overflows because loops don't change the stack height.
    // Note: API interrupts for debugging purposes can execute arbitrary JS,
    // and we don't guard against that here. So for very particular (and presumably
    // very unlikely) circumstances, debugging sessions can cause crashes.
    // To properly fix that, we should implement lazy-deopt support for Wasm.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_stack_guard_loop_impl(args, isolate).ptr()
}

#[inline(always)]
// DCHECK_EQ(0, args.length());
pub unsafe fn runtime_wasm_stack_guard_loop_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    isolate.stack_guard().handle_interrupts(InterruptLevel::NoHeapWrites)
}

pub unsafe fn runtime_wasm_compile_lazy(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_compile_lazy_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_compile_lazy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let func_index = args.smi_value_at(1);
    // Note: This runtime function *must not* cause a GC, because the calling
    // builtin (also called "WasmCompileLazy") spilled all arguments to the call
    // but those are never visited by GC.
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    // A raw pointer is fine here, as the native module is kept alive by the
    // caller implicitly (via the `WasmTrustedInstanceData`).
    let native_module = trusted_instance_data.native_module();
    rt::dcheck!(isolate.context().base.is_null());
    // DCHECK(trusted_instance_data->has_native_context());
    isolate.set_context(Tagged::from_tagged(trusted_instance_data.native_context()));
    compile_lazy(isolate, native_module, func_index);
    native_module.counter_updates().publish(isolate);
    TaggedObject::from_tagged_impl(Smi::from_int(jump_table_offset(native_module.module(), func_index)).base)
}

pub unsafe fn allocate_feedback_vector(
    isolate: Ptr<Isolate>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    declared_func_index: i32,
) -> Tagged<FixedArray> {
    rt::dcheck!(isolate.context().base.is_null());
    isolate.set_context(Tagged::from_tagged(trusted_instance_data.native_context()));
    let module = trusted_instance_data.native_module().module();
    let func_index = declared_func_index.wrapping_add(module.num_imported_functions as i32);
    let num_slots = num_feedback_slots(module, func_index);
    let vector = isolate.factory().new_fixed_array_with_zeroes::<Isolate>(num_slots as u32, AllocationType::Young);
    // DCHECK_EQ(trusted_instance_data->feedback_vectors()->get(declared_func_index), Smi::zero());
    trusted_instance_data.feedback_vectors().set_value(
        declared_func_index as u32,
        TaggedObject::from_tagged_impl(vector.deref().base.base),
        DEFAULT_MODE,
    );
    isolate.set_context(Tagged::new());
    vector.deref()
}

pub unsafe fn runtime_wasm_allocate_feedback_vector(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_feedback_vector_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_feedback_vector_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    rt::dcheck!(isolate.is_on_central_stack());
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // DCHECK(v8_flags.wasm_inlining);
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let declared_func_index = args.smi_value_at(1);
    let native_module_stack_slot = args.address_of_arg_at(2).cast::<Ptr<NativeModule>>();
    let native_module = trusted_instance_data.native_module();
    // We have to save the native_module on the stack, in case the allocation
    // triggers a GC and we need the module to scan LiftoffSetupFrame stack frame.
    *native_module_stack_slot.m() = native_module;
    TaggedObject::from_tagged_impl(
        allocate_feedback_vector(isolate, trusted_instance_data, declared_func_index).base.base,
    )
}

pub unsafe fn runtime_wasm_liftoff_deopt_finish(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_liftoff_deopt_finish_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_liftoff_deopt_finish_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // Destroy the Deoptimizer object stored on the isolate.
    let deopt_frame_count = Deoptimizer::delete_for_wasm(isolate);
    let mut i: usize = 0;
    // For each liftoff frame, replace the smi in the feedback vector slot holding
    // the declared function index with the actual feedback vector from the
    // WasmTrustedInstanceData. If it doesn't exist yet, it needs to be allocated
    // (which is also the reason why this wasn't done by the deoptimizer already.)
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !it.done() {
            let frame = it.frame();
            if frame.is_wasm() && WasmFrame::cast(frame).wasm_code().is_liftoff() {
                let wasm_frame = WasmFrame::cast(frame);
                let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
                    wasm_frame.dyn_trusted_instance_data(),
                    isolate,
                );
                let vector_address =
                    wasm_frame.fp().wrapping_sub(WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET as usize);
                let feedback_slot_value = TaggedObject::with_usize(*memory::<isize>(vector_address) as usize);
                check!(feedback_slot_value.is_smi(), c"feedback_slot_value.IsSmi()");
                let declared_func_index = cast::<Smi, Object, _, TaggedSmi>(feedback_slot_value).value();
                let mut vector = trusted_instance_data.feedback_vectors().get(declared_func_index as u32);
                // If the vector doesn't exist, allocate a new feedback vector. This
                // happens if the corresponding function wasn't executed in Liftoff yet
                // for this particular module instantiation.
                if vector.eq(Smi::zero().base) {
                    if V8_FLAGS.trace_deopt_verbose.to_value() {
                        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
                        let module_func_index = (trusted_instance_data.native_module().num_imported_functions() as i32)
                            .wrapping_add(declared_func_index);
                        let code = trusted_instance_data.native_module().get_code(module_func_index as u32);
                        rt::temp!(t, string);
                        printf(
                            c"Wasm deoptimization: allocating feedback vector for function %s [%d]\n".p(),
                            rt::va!(
                                if !code.is_null() {
                                    code.debug_name(t.p());
                                    t.live().c_str()
                                } else {
                                    c"<no code object>".p()
                                },
                                module_func_index
                            ),
                        );
                    }
                    vector.assign(
                        allocate_feedback_vector(isolate, trusted_instance_data, declared_func_index).base.base,
                    );
                }
                rt::memcpy_inline(
                    Ptr::new(vector_address as *mut rt::c_void),
                    vector.p().cast::<rt::c_void>(),
                    size_of::<isize>(),
                );
                i = i.wrapping_add(1);
                if i == deopt_frame_count {
                    // All deopt frames have been visited.
                    break;
                }
            }
            it.advance();
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn replace_js_to_wasm_wrapper(
    isolate: Ptr<Isolate>,
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    function_index: i32,
    wrapper_code: Tagged<Code>,
) {
    let mut func_ref = <Tagged<WasmFuncRef>>::new();
    // Always expect a func_ref. If this fails, we are maybe compiling a wrapper
    // for the start function. This function is only called once, so this should
    // not happen.
    check!(
        trusted_instance_data.try_get_func_ref(function_index, func_ref.p()),
        c"trusted_instance_data->try_get_func_ref(function_index, &func_ref)"
    );
    let mut external_function = <Tagged<JSFunction>>::new();
    check!(
        func_ref.internal(IsolateForSandbox::from_isolate(isolate)).try_get_external(external_function.p()),
        c"func_ref->internal(isolate)->try_get_external(&external_function)"
    );
    check!(
        external_function.shared().has_wasm_exported_function_data(IsolateForSandbox::from_isolate(isolate)),
        c"external_function->shared()->HasWasmExportedFunctionData(isolate)"
    );
    external_function.update_code(isolate, wrapper_code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

pub unsafe fn runtime_tier_up_js_to_wasm_wrapper(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_tier_up_js_to_wasm_wrapper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_tier_up_js_to_wasm_wrapper_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    // Avoid allocating a HandleScope and handles on the fast path.
    let mut function_data =
        sbx_cast::<WasmExportedFunctionData, _, CastTraitsWasmExportedFunctionData>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(args.index(0)));
    let mut trusted_data = function_data.instance_data();
    let module = trusted_data.module();
    let function_index = function_data.function_index();
    let function = module.functions.index(function_index as usize);
    let sig_id = module.canonical_sig_id(function.sig_index);
    let sig = get_type_canonicalizer().lookup_function_signature(sig_id);
    let mut wrapper_code = WasmExportWrapperCache::get(isolate, sig_id);
    if wrapper_code.base.is_null() {
        // Set the context on the isolate and open a handle scope for allocation of
        // new objects. Wrap {trusted_data} in a handle so it survives GCs.
        rt::dcheck!(isolate.context().base.is_null());
        isolate.set_context(Tagged::from_tagged(trusted_data.native_context()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let trusted_data_handle = <DirectHandle<WasmTrustedInstanceData>>::with_object(trusted_data, isolate);
        let new_wrapper_code = JSToWasmWrapperCompilationUnit::compile_js_to_wasm_wrapper(isolate, sig);
        // Compilation must have installed the wrapper into the cache.
        // DCHECK_EQ(*new_wrapper_code, wasm::WasmExportWrapperCache::Get(isolate, sig_id));
        // Reset raw pointers still needed outside the slow path.
        wrapper_code = new_wrapper_code.deref();
        trusted_data = trusted_data_handle.deref();
        function_data = <Tagged<WasmExportedFunctionData>>::new();
    }
    // Replace the wrapper for the function that triggered the tier-up.
    // This is to ensure that the wrapper is replaced, even if the function
    // is implicitly exported and is not part of the export_table.
    replace_js_to_wasm_wrapper(isolate, trusted_data, function_index, wrapper_code);
    // Iterate over all exports to replace eagerly the wrapper for all functions
    // that share the signature of the function that tiered up.
    for exp in rt::values(module.export_table.begin().__i, module.export_table.end().__i) {
        if exp.kind != EXTERNAL_FUNCTION {
            continue;
        }
        let index = exp.index as i32;
        if index == function_index {
            // Already replaced.
            continue;
        }
        let exp_function = module.functions.index(index as usize);
        if !module.canonical_sig_id(exp_function.sig_index).eq(sig_id) {
            // Different signature.
            continue;
        }
        replace_js_to_wasm_wrapper(isolate, trusted_data, index, wrapper_code);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_wasm_external_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_is_wasm_external_function_impl(args, isolate).ptr()
}

#[inline(always)]
// DCHECK_EQ(1, args.length());
pub unsafe fn runtime_is_wasm_external_function_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(WasmExternalFunction::is_wasm_external_function(args.index(0))).base.base,
    )
}

pub unsafe fn runtime_tier_up_wasm_to_js_wrapper(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_tier_up_wasm_to_js_wrapper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_tier_up_wasm_to_js_wrapper_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let import_data = <DirectHandle<WasmImportData>>::with_object(
        sbx_cast::<WasmImportData, _, CastTraitsWasmImportData>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(args.index(0))),
        isolate,
    );
    rt::dcheck!(isolate.context().base.is_null());
    isolate.set_context(Tagged::from_tagged(import_data.native_context()));
    let sig = import_data.sig();
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    // Compile a wrapper for the target callable.
    let mut callable = <DirectHandle<JSReceiver>>::with_object(
        cast::<JSReceiver, Union<JSReceiver, Undefined>, _, Tagged<JSReceiver>>(import_data.callable()),
        isolate,
    );
    let suspend = import_data.suspend();
    // We don't need to care about exactness of the import here, because that
    // has already been validated (hence no LinkError can happen here).
    let expected_type = CanonicalValueType::ref_(sig.index(), SharedFlag::new(false), RefTypeKind::Function);
    rt::local!(
        resolved = ResolvedWasmImport::construct(
            DirectHandle::new(),
            -1,
            callable,
            expected_type,
            sig,
            WellKnownImport::Uninstantiated
        )
    );
    let kind = resolved.kind();
    callable = resolved.callable();
    rt::dcheck!(!matches!(kind, ImportCallKind::LinkError));
    rt::dcheck!(!matches!(kind, ImportCallKind::WasmToWasm));
    rt::dcheck!(!matches!(kind, ImportCallKind::ReexportedJSFunction));
    let mut expected_arity = sig.parameter_count() as i32;
    if matches!(kind, ImportCallKind::JSFunction) {
        expected_arity = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable)
            .shared()
            .internal_formal_parameter_count_without_receiver() as i32;
    }
    // Lookup or compile a wrapper. The returned wrapper handle is not needed
    // because get_compiled updates the code pointer table entry in-place.
    let cache = get_wasm_import_wrapper_cache();
    Ptr::to(
        &mut rt::scoped(cache.get_compiled(isolate, ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend))).0,
    );
    cache.publish_counter_updates(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_tier_up(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_trigger_tier_up_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trigger_tier_up_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    {
        // The main code does not allocate, but interrupt handling below could.
        // DCHECK_EQ(1, args.length());
        let trusted_data =
            trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
        rt::local!(frame_finder = FrameFinder::construct(isolate, initializer_list::of(&[StackFrame::EXIT])));
        let frame = frame_finder.frame();
        let mut func_index = frame.get_innermost_function_index();
        // DCHECK_EQ(trusted_data, frame->trusted_instance_data());
        if V8_FLAGS.wasm_sync_tier_up.to_value()
            && !V8_FLAGS.wasm_generate_compilation_hints.to_value()
            && !V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
        {
            if !trusted_data.native_module().has_code_with_tier(func_index as u32, ExecutionTier::Turbofan) {
                tier_up_now_for_testing(isolate, trusted_data, func_index);
            }
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index = declared_function_index(trusted_data.module(), func_index);
            trusted_data.tiering_budget_array().offset(array_index as isize).store(
                initial_tiering_budget(trusted_data.module().functions.index(func_index as usize)),
                MEMORY_ORDER_RELAXED,
            );
        } else if V8_FLAGS.wasm_generate_compilation_hints.to_value()
            || V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
        {
            // In this case, we do not tierup functions. However we have to remember
            // that we marked them for tierup.
            let _marked_for_tierup_mutex_guard =
                rt::scoped(MutexGuard::new(trusted_data.module().compilation_hints_mutex.p()));
            trusted_data.module().marked_for_tierup.emplace_i32(func_index.p());
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index = declared_function_index(trusted_data.module(), func_index);
            trusted_data.tiering_budget_array().offset(array_index as isize).store(
                initial_tiering_budget(trusted_data.module().functions.index(func_index as usize)),
                MEMORY_ORDER_RELAXED,
            );
        } else {
            trigger_tier_up(isolate, trusted_data, func_index);
        }
    }
    // We're reusing this interrupt mechanism to interrupt long-running loops.
    let check = StackLimitCheck::new(isolate);
    // We don't need to handle stack overflows here, because the function that
    // performed this runtime call did its own stack check at its beginning.
    // However, we can't DCHECK(!check.js_has_overflowed()) here, because the
    // additional stack space used by the CEntryStub and this runtime function
    // itself might have pushed us above the limit where a stack check would
    // fail.
    if check.interrupt_requested(InterruptLevel::AnyEffect) {
        // Note: This might trigger a GC, which invalidates the {args} object (see
        // https://crbug.com/v8/13036#2).
        let result = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
        if is_exception_hole_object(result) {
            return result;
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_i32_atomic_wait(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_i32_atomic_wait_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_i32_atomic_wait_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let memory_index = args.smi_value_at(1);
    let offset_double = args.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = number_to_int32(args.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(4));
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = trusted_instance_data.memory_object(memory_index).backing_store()
    );
    // Should have trapped if address was OOB.
    // DCHECK_LT(offset, backing_store->byte_length());
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*backing_store.arrow_mut().is_shared().to_ref() || !isolate.allow_atomics_wait() {
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(c"Atomics.wait".p(), AllocationType::Young),
            )]),
        );
    }
    FutexEmulation::wait_wasm32(isolate, backing_store.raw(), offset, expected_value, timeout_ns.as_int64(Ptr::null()))
}

pub unsafe fn runtime_wasm_i64_atomic_wait(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_i64_atomic_wait_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_i64_atomic_wait_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let memory_index = args.smi_value_at(1);
    let offset_double = args.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(4));
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = trusted_instance_data.memory_object(memory_index).backing_store()
    );
    // Should have trapped if address was OOB.
    // DCHECK_LT(offset, backing_store->byte_length());
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*backing_store.arrow_mut().is_shared().to_ref() || !isolate.allow_atomics_wait() {
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(c"Atomics.wait".p(), AllocationType::Young),
            )]),
        );
    }
    FutexEmulation::wait_wasm64(
        isolate,
        backing_store.raw(),
        offset,
        expected_value.as_int64(Ptr::null()),
        timeout_ns.as_int64(Ptr::null()),
    )
}

pub trait WaitWasmManagedObject<T>: Sized {
    unsafe fn wait_wasm_managed_object(
        isolate: Ptr<Isolate>,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: T,
        rel_timeout_ns: isize,
    ) -> TaggedObject;
}

pub unsafe fn wasm_managed_object_wait<T: Copy>(
    isolate: Ptr<Isolate>,
    object: TaggedHeapObject,
    field_offset: i32,
    expected_value: T,
    waitqueue: TaggedHeapObject,
    timeout_ns: Tagged<BigInt>,
) -> TaggedObject
where
    FutexEmulation: WaitWasmManagedObject<T>,
{
    if !V8_FLAGS.wasm_skip_null_checks.to_value()
        && (object.base.eq(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base)
            || waitqueue.base.eq(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base))
    {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapNullDereference, initializer_list::new());
    }
    if !HeapLayout::in_any_shared_space(object) || !isolate.allow_atomics_wait() {
        let op_name: Ptr<i8> = if is_wasm_struct_heap_object(object) { c"struct.wait".p() } else { c"array.wait".p() };
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(op_name, AllocationType::Young),
            )]),
        );
    }
    <FutexEmulation as WaitWasmManagedObject<T>>::wait_wasm_managed_object(
        isolate,
        object,
        field_offset,
        cast::<Managed<FutexManagedObjectWaitList>, HeapObject, _, Tagged<Managed<FutexManagedObjectWaitList>>>(
            waitqueue,
        ),
        expected_value,
        timeout_ns.as_int64(Ptr::null()),
    )
}

pub unsafe fn runtime_wasm_managed_object_wait32(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait32_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait32_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let object = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    let field_offset = args.smi_value_at(1);
    let expected_value: i32 = rt::f64_to_i32(args.number_value_at(2));
    let waitqueue = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(4));
    wasm_managed_object_wait(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_managed_object_wait64(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait64_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait64_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let object = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    let field_offset = args.smi_value_at(1);
    let expected_value = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(2));
    let waitqueue = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(4));
    wasm_managed_object_wait(isolate, object, field_offset, expected_value.as_int64(Ptr::null()), waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_managed_object_wait_ref(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait_ref_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait_ref_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let object = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    let field_offset = args.smi_value_at(1);
    let expected_value = args.index(2);
    let waitqueue = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.index(4));
    wasm_managed_object_wait(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_waitqueue_new(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_waitqueue_new_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_waitqueue_new_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // Memory fence is implemented in Managed<>::from.
    rt::scoped!(shared_ptr<FutexManagedObjectWaitList>, ptr = make_shared::<FutexManagedObjectWaitList>());
    let managed = Managed::<FutexManagedObjectWaitList>::from(
        isolate,
        size_of::<FutexManagedObjectWaitList>(),
        shared_ptr::new_copy(ptr),
        AllocationType::SharedOld,
    );
    TaggedObject::from_tagged_impl(managed.deref().base.base)
}

pub unsafe fn throw_table_out_of_bounds(
    isolate: Ptr<Isolate>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> TaggedObject {
    // Handle out-of-bounds access here in the runtime call, rather
    // than having the lower-level layers deal with JS exceptions.
    if isolate.context().base.is_null() {
        isolate.set_context(Tagged::from_tagged(trusted_instance_data.native_context()));
    }
    throw_wasm_error(isolate, MessageTemplate::WasmTrapTableOutOfBounds, initializer_list::new())
}

pub unsafe fn runtime_wasm_ref_func(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_ref_func_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_ref_func_impl(args: RuntimeArgumentsWithoutHandles, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let function_index = args.positive_smi_value_at(1);
    TaggedObject::from_tagged_impl(
        WasmTrustedInstanceData::get_or_create_func_ref(
            isolate,
            trusted_instance_data,
            function_index as i32,
            PrecreateExternal::OnlyInternalFunction,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_wasm_internal_function_create_external(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_internal_function_create_external_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_internal_function_create_external_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    // TODO(14564): Pass WasmFuncRef here instead of WasmInternalFunction.
    let internal = <DirectHandle<WasmInternalFunction>>::with_object(
        trusted_cast::<WasmInternalFunction, Object, _, Tagged<WasmInternalFunction>>(args.index(0)),
        isolate,
    );
    TaggedObject::from_tagged_impl(WasmInternalFunction::get_or_create_external(internal).deref().base.base)
}

pub unsafe fn runtime_wasm_function_table_get(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_function_table_get_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_function_table_get_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let table_index = args.positive_smi_value_at(1);
    let entry_index = args.positive_smi_value_at(2);
    // DCHECK_LT(table_index, trusted_instance_data->tables()->ulength().value());
    let table = direct_handle_tagged::<WasmTableObject, _, Handle_2<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(trusted_instance_data.tables().get(table_index)),
        isolate,
    );
    // We only use the runtime call for lazily initialized function references.
    // DCHECK(trusted_instance_data->dispatch_table(table_index) !=
    //     *isolate->factory()->empty_wasm_dispatch_table());
    if !table.is_in_bounds(entry_index) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapTableOutOfBounds, initializer_list::new());
    }
    WasmTableObject::get(isolate, table, entry_index).deref_object()
}

pub unsafe fn runtime_wasm_function_table_set(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_function_table_set_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_function_table_set_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let table_index = args.positive_smi_value_at(1);
    let entry_index = args.positive_smi_value_at(2);
    let element = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(3), isolate);
    // DCHECK_LT(table_index, trusted_instance_data->tables()->ulength().value());
    let table = direct_handle_tagged::<WasmTableObject, _, Handle_2<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(trusted_instance_data.tables().get(table_index)),
        isolate,
    );
    // We only use the runtime call for lazily initialized function references.
    // DCHECK(trusted_instance_data->dispatch_table(table_index) !=
    //     *isolate->factory()->empty_wasm_dispatch_table());
    if !table.is_in_bounds(entry_index) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapTableOutOfBounds, initializer_list::new());
    }
    let dispatch_table =
        <DirectHandle<WasmDispatchTable>>::with_object(trusted_instance_data.dispatch_table(table_index), isolate);
    WasmTableObject::set(isolate, table, dispatch_table, entry_index, element);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_init(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_init_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_init_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let table_index = args.positive_smi_value_at(1);
    let elem_segment_index = args.positive_smi_value_at(2);
    const {
        assert!(
            V8_MAX_WASM_TABLE_SIZE < SMI_MAX_VALUE as usize,
            "Make sure clamping to Smi range doesn't make an invalid call valid"
        )
    };
    let dst = args.positive_smi_value_at(3);
    let src = args.positive_smi_value_at(4);
    let count = args.positive_smi_value_at(5);
    rt::dcheck!(!isolate.context().base.is_null());
    let opt_error = WasmTrustedInstanceData::init_table_entries(
        isolate,
        trusted_instance_data,
        table_index,
        elem_segment_index,
        dst,
        src,
        count,
    );
    if opt_error.has_value() {
        return throw_wasm_error(isolate, *opt_error.value_mut(), initializer_list::new());
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_copy(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_copy_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_copy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let table_dst_index = args.positive_smi_value_at(1);
    let table_src_index = args.positive_smi_value_at(2);
    const {
        assert!(
            V8_MAX_WASM_TABLE_SIZE < SMI_MAX_VALUE as usize,
            "Make sure clamping to Smi range doesn't make an invalid call valid"
        )
    };
    let dst = args.positive_smi_value_at(3);
    let src = args.positive_smi_value_at(4);
    let count = args.positive_smi_value_at(5);
    rt::dcheck!(!isolate.context().base.is_null());
    let oob = !WasmTrustedInstanceData::copy_table_entries(
        isolate,
        trusted_instance_data,
        table_dst_index,
        table_src_index,
        dst,
        src,
        count,
    );
    if oob {
        return throw_table_out_of_bounds(isolate, trusted_instance_data);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_grow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_grow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_grow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    rt::dcheck!(isolate.is_on_central_stack());
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let table_index = args.positive_smi_value_at(1);
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(2), isolate);
    let delta = args.positive_smi_value_at(3);
    let table = <DirectHandle<WasmTableObject>>::with_object(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(trusted_instance_data.tables().get(table_index)),
        isolate,
    );
    let dispatch_table =
        <DirectHandle<WasmDispatchTable>>::with_object(trusted_instance_data.dispatch_table(table_index), isolate);
    let result = WasmTableObject::grow(isolate, table, dispatch_table, delta, value);
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

pub unsafe fn runtime_wasm_table_fill(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_fill_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_fill_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let table_index = args.positive_smi_value_at(1);
    let start = args.positive_smi_value_at(2);
    let value = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(3), isolate);
    let count = args.positive_smi_value_at(4);
    let table = <DirectHandle<WasmTableObject>>::with_object(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(trusted_instance_data.tables().get(table_index)),
        isolate,
    );
    let table_size = table.current_length() as u32;
    if start > table_size {
        return throw_table_out_of_bounds(isolate, trusted_instance_data);
    }
    // Even when table.fill goes out-of-bounds, as many entries as possible are
    // put into the table. Only afterwards we trap.
    let fill_count = count.min(table_size.wrapping_sub(start));
    if fill_count < count {
        return throw_table_out_of_bounds(isolate, trusted_instance_data);
    }
    let dispatch_table =
        <DirectHandle<WasmDispatchTable>>::with_object(trusted_instance_data.dispatch_table(table_index), isolate);
    WasmTableObject::fill(isolate, table, dispatch_table, start, value, fill_count);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Returns true if any breakpoint was hit, false otherwise.
pub unsafe fn execute_wasm_debug_breaks(
    isolate: Ptr<Isolate>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    frame: Ptr<WasmFrame>,
) -> bool {
    let script = <DirectHandle<Script>>::with_object(trusted_instance_data.module_object().script(), isolate);
    let debug_info = trusted_instance_data.native_module().get_debug_info();
    // Enter the debugger.
    rt::object!(debug_scope = DebugScope::construct(isolate.debug()));
    // Check for instrumentation breakpoints first, but still execute regular
    // breakpoints afterwards.
    let mut paused_on_instrumentation = false;
    // DCHECK_EQ(script->break_on_entry(), !!trusted_instance_data->break_on_entry());
    if script.break_on_entry() {
        let maybe_on_entry_breakpoints =
            WasmScript::check_break_points(isolate, script, WasmScript::ON_ENTRY_BREAKPOINT_POSITION, frame.id());
        script.set_break_on_entry(false);
        // Update the "break_on_entry" flag on all live instances.
        let weak_instance_list = script.wasm_weak_instance_list();
        let weak_instance_len = *Ptr::to(&mut weak_instance_list.length()).value_move();
        for i in 0..weak_instance_len {
            if weak_instance_list.get(i).is_cleared_weak() {
                continue;
            }
            cast::<WasmInstanceObject, HeapObject, _, Tagged<WasmInstanceObject>>(
                weak_instance_list.get(i).get_heap_object_weak(),
            )
            .trusted_data(IsolateForSandbox::from_isolate(isolate))
            .set_break_on_entry(false as u8);
        }
        // DCHECK(!trusted_instance_data->break_on_entry());
        if !maybe_on_entry_breakpoints.is_null() {
            isolate.debug().on_instrumentation_break();
            if isolate.debug().has_scheduled_restart_frame() {
                return true;
            }
            paused_on_instrumentation = true;
        }
    }
    // Check whether we hit a breakpoint.
    let mut breakpoints = <DirectHandle<FixedArray>>::new();
    if isolate.debug().break_points_active()
        && WasmScript::check_break_points(isolate, script, frame.dyn_position(), frame.id()).to_handle(breakpoints.p())
    {
        debug_info.clear_stepping(isolate);
        let step_action = isolate.debug().last_step_action();
        let break_reasons = isolate.debug().scheduled_break_on_next_function_call();
        isolate.debug().clear_stepping();
        // We hit one or several breakpoints. Notify the debug listeners.
        isolate.debug().on_debug_break(breakpoints, step_action, break_reasons);
        return true;
    }
    if debug_info.is_stepping(frame) && !debug_info.is_frame_blackboxed(frame) {
        debug_info.clear_stepping(isolate);
        let step_action = isolate.debug().last_step_action();
        let break_reasons = isolate.debug().scheduled_break_on_next_function_call();
        isolate.debug().clear_stepping();
        if isolate.debug().continue_stepping_if_skipped(step_action) {
            return true;
        }
        isolate.debug().on_debug_break(
            DirectHandle::from_handle(isolate.factory().empty_fixed_array()),
            step_action,
            break_reasons,
        );
        return true;
    }
    paused_on_instrumentation
}

pub unsafe fn runtime_wasm_debug_break(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_debug_break_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_debug_break_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    rt::local!(
        frame_finder =
            FrameFinder::construct(isolate, initializer_list::of(&[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK]))
    );
    let frame = frame_finder.frame();
    let trusted_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(frame.dyn_trusted_instance_data(), isolate);
    isolate.set_context(Tagged::from_tagged(trusted_data.native_context()));
    if !execute_wasm_debug_breaks(isolate, trusted_data, frame) {
        // We did not hit a breakpoint. If we are in stepping code, but the user did
        // not request stepping, clear this (to save further calls into this runtime
        // function).
        let debug_info = trusted_data.native_module().get_debug_info();
        debug_info.clear_stepping_wasm_frame(frame);
    }
    if isolate.debug().is_restart_frame_scheduled() {
        return isolate.terminate_execution();
    }
    // Execute a stack check before leaving this function. This is to handle any
    // interrupts set by the debugger (e.g. termination), but also to execute Wasm
    // code GC to get rid of temporarily created Wasm code.
    let check = StackLimitCheck::new(isolate);
    if check.interrupt_requested(InterruptLevel::AnyEffect) {
        let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
        // Interrupt handling can create an exception, including the
        // termination exception.
        if is_exception_hole_object(interrupt_object) {
            return interrupt_object;
        }
        rt::dcheck!(is_undefined_object(interrupt_object));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[cfg_attr(sanitizer, sanitize(thread = "off"))]
pub unsafe fn wasm_array_copy_impl(
    isolate: Ptr<Isolate>,
    dst_array: Tagged<WasmArray>,
    dst_index: u32,
    src_array: Tagged<WasmArray>,
    src_index: u32,
    length: u32,
) -> TaggedObject {
    rt::dcheck!(length > 0);
    let overlapping_ranges = dst_array.base.base.ptr() == src_array.base.base.ptr()
        && if dst_index < src_index {
            dst_index.wrapping_add(length) > src_index
        } else {
            src_index.wrapping_add(length) > dst_index
        };
    let element_type = src_array.map().wasm_type_info().element_type();
    if element_type.is_ref() {
        let dst_slot = dst_array.element_slot(dst_index);
        let src_slot = src_array.element_slot(src_index);
        if overlapping_ranges {
            isolate.heap_mut().move_range_compressed_object_slot(
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            isolate.heap_mut().copy_range_compressed_object_slot(
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    } else {
        let dst = Ptr::new(dst_array.element_address(dst_index) as *mut rt::c_void);
        let src = Ptr::new(src_array.element_address(src_index) as *mut rt::c_void);
        let copy_size = length.wrapping_mul(element_type.value_kind_size() as u32) as usize;
        if overlapping_ranges {
            mem_move(dst, src, copy_size);
        } else {
            mem_copy(dst, src, copy_size);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Assumes copy ranges are in-bounds and copy length > 0.
/// TODO(manoskouk): Unify part of this with the implementation in
/// wasm-extern-refs.cc
pub unsafe fn runtime_wasm_array_copy(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Assumes copy ranges are in-bounds and copy length > 0.
    // TODO(manoskouk): Unify part of this with the implementation in
    // wasm-extern-refs.cc
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_copy_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_copy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let dst_array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(0));
    let dst_index = args.positive_smi_value_at(1);
    let src_array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(2));
    let src_index = args.positive_smi_value_at(3);
    let length = args.positive_smi_value_at(4);
    wasm_array_copy_impl(isolate, dst_array, dst_index, src_array, src_index, length)
}

pub unsafe fn runtime_wasm_allocate_descriptor_struct(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_descriptor_struct_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_descriptor_struct_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let trusted_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let map = <DirectHandle<Map>>::with_object(cast::<Map, Object, _, Tagged<Map>>(args.index(1)), isolate);
    let type_index = ModuleTypeIndex { base: TypeIndex { index: args.positive_smi_value_at(2) } };
    let first_field = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(3), isolate);
    if V8_FLAGS.wasm_merged_descriptors.to_value() {
        return TaggedObject::from_tagged_impl(
            WasmCustomMap::allocate_uninitialized(isolate, trusted_data, type_index, map, first_field)
                .deref()
                .base
                .base,
        );
    }
    TaggedObject::from_tagged_impl(
        WasmStruct::allocate_descriptor_uninitialized(isolate, trusted_data, type_index, map, first_field)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_wasm_array_new_segment(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_new_segment_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_new_segment_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let is_numeric = args.positive_smi_value_at(1) == 0;
    let segment_index = args.positive_smi_value_at(2);
    let offset = args.positive_smi_value_at(3);
    let length = args.positive_smi_value_at(4);
    let rtt = <DirectHandle<Map>>::with_object(cast::<Map, Object, _, Tagged<Map>>(args.index(5)), isolate);
    let type_info = rtt.wasm_type_info();
    let element_type = type_info.element_type();
    let allocation: AllocationType =
        if *type_info.type_().is_shared().to_ref() { AllocationType::SharedOld } else { AllocationType::Young };
    let element_size = element_type.value_kind_size() as u32;
    // This check also implies no overflow.
    if length > WasmArray::max_length_u32(element_size) as u32 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayTooLarge, initializer_list::new());
    }
    if is_numeric {
        rt::dcheck!(element_type.base.is_numeric());
        // No chance of overflow due to the check a few lines above.
        let length_in_bytes = length.wrapping_mul(element_size);
        let segment_source = trusted_instance_data.data_segments().get(segment_index);
        if !is_in_bounds_u32(offset, length_in_bytes, segment_source.length()) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
        }
        let source = trusted_instance_data
            .native_module()
            .wire_bytes()
            .add(segment_source.offset() as usize)
            .add(offset as usize);
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_wasm_array_from_memory(length, rtt, allocation, element_type, source)
                .deref()
                .base
                .base,
        )
    } else {
        rt::dcheck!(element_type.base.is_ref());
        let elem_segment_raw = DirectHandle::<Object, Handle<Object>>::with_object_object(
            trusted_instance_data.element_segments().get(segment_index),
            isolate,
        );
        let module_elem_segment = trusted_instance_data.module().elem_segments.index(segment_index as usize);
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if is_fixed_array(elem_segment_raw.deref_object()) {
            *Ptr::to(&mut cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(elem_segment_raw).ulength())
                .value_move()
        } else {
            module_elem_segment.element_count
        };
        if !is_in_bounds_usize(offset as usize, length as usize, segment_length as usize) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapElementSegmentOutOfBounds,
                initializer_list::new(),
            );
        }
        let result = isolate.factory().new_wasm_array_from_element_segment(
            trusted_instance_data,
            segment_index,
            offset,
            length,
            rtt,
            allocation,
            element_type,
        );
        if is_smi_object(result.deref_object()) {
            throw_wasm_error(
                isolate,
                MessageTemplate::from_raw(cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value()),
                initializer_list::new(),
            )
        } else {
            result.deref_object()
        }
    }
}

#[cfg_attr(sanitizer, sanitize(thread = "off"))]
pub unsafe fn wasm_array_init_segment_impl(
    isolate: Ptr<Isolate>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    is_numeric: bool,
    segment_index: u32,
    array: DirectHandle<WasmArray>,
    array_index: u32,
    segment_offset: u32,
    length: u32,
) -> TaggedObject {
    let element_type = array.map().wasm_type_info().element_type();
    if is_numeric {
        rt::dcheck!(element_type.base.is_numeric());
        if !is_in_bounds_u32(array_index, length, array.length()) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
        }
        // No chance of overflow, due to the check above and the limit in array
        // length.
        let length_in_bytes = length.wrapping_mul(element_type.value_kind_size() as u32);
        let segment_source = trusted_instance_data.data_segments().get(segment_index);
        if !is_in_bounds_u32(segment_offset, length_in_bytes, segment_source.length()) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
        }
        let wire_bytes = trusted_instance_data.native_module().wire_bytes();
        let source = wire_bytes.begin().offset(segment_source.offset() as isize).offset(segment_offset as isize);
        let dest = Ptr::new(array.element_address(array_index) as *mut rt::c_void);
        mem_copy(dest, source.cast(), length_in_bytes as usize);
        TaggedObject::from_tagged_impl(isolate.factory().undefined_value().deref().base.base)
    } else {
        rt::dcheck!(element_type.base.is_ref());
        let elem_segment_raw = DirectHandle::<Object, Handle<Object>>::with_object_object(
            trusted_instance_data.element_segments().get(segment_index),
            isolate,
        );
        let module_elem_segment = trusted_instance_data.module().elem_segments.index(segment_index as usize);
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if is_fixed_array(elem_segment_raw.deref_object()) {
            *Ptr::to(&mut cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(elem_segment_raw).ulength())
                .value_move()
        } else {
            module_elem_segment.element_count
        };
        if !is_in_bounds_usize(segment_offset as usize, length as usize, segment_length as usize) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapElementSegmentOutOfBounds,
                initializer_list::new(),
            );
        }
        if !is_in_bounds_u32(array_index, length, array.length()) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
        }
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let opt_error = initialize_element_segment(
            isolate,
            trusted_instance_data,
            segment_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        if opt_error.has_value() {
            return throw_wasm_error(isolate, *opt_error.value_mut(), initializer_list::new());
        }
        let elements = direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(
                trusted_instance_data.element_segments().get(segment_index),
            ),
            isolate,
        );
        if length > 0 {
            isolate.heap_mut().copy_range_compressed_object_slot(
                array.deref().base,
                array.element_slot(array_index),
                elements.raw_field_of_element_at(segment_offset),
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        TaggedObject::from_tagged_impl(isolate.factory().undefined_value().deref().base.base)
    }
}

pub unsafe fn runtime_wasm_array_init_segment(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_init_segment_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_init_segment_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(7, args.length());
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let is_numeric = args.positive_smi_value_at(1) == 0;
    let segment_index = args.positive_smi_value_at(2);
    let array =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(3)), isolate);
    let array_index = args.positive_smi_value_at(4);
    let segment_offset = args.positive_smi_value_at(5);
    let length = args.positive_smi_value_at(6);
    wasm_array_init_segment_impl(
        isolate,
        trusted_instance_data,
        is_numeric,
        segment_index,
        array,
        array_index,
        segment_offset,
        length,
    )
}

/// Allocate a new suspender, and prepare for stack switching by updating the
/// active continuation, active suspender and stack limit.
pub unsafe fn runtime_wasm_allocate_suspender(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Allocate a new suspender, and prepare for stack switching by updating the
    // active continuation, active suspender and stack limit.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_suspender_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_suspender_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let suspender = isolate.factory().new_wasm_suspender_object_initialized();
    // Update the stack state.
    rt::scoped!(unique_ptr<StackMemory, default_delete<StackMemory>>, target_stack = isolate.stack_pool().get_or_allocate());
    target_stack.jmpbuf().m().parent = Ptr::null();
    target_stack.jmpbuf().m().stack_limit = target_stack.jslimit();
    target_stack.jmpbuf().m().sp = target_stack.base();
    target_stack.jmpbuf().m().fp = NULL_ADDRESS;
    target_stack.jmpbuf().m().state = StackState::Suspended;
    target_stack.jmpbuf().m().is_on_central_stack = false;
    if V8_FLAGS.wasm_wasmfx.to_value() {
        // For now JSPI does not use the WasmStackObject, and it is only set here
        // because it is expected by WasmFX.
        target_stack.set_stack_obj(isolate.factory().new_wasm_stack_object(target_stack.get()).deref());
    }
    // Update the suspender state.
    let active_suspender = isolate.isolate_data_mut().active_suspender();
    // The active suspender is about to become inactive. Record the currently
    // active stack for when we return to this suspender.
    // DCHECK_NULL(active_suspender->stack());
    active_suspender.set_stack(isolate.isolate_data_mut().active_stack());
    suspender.set_parent(active_suspender, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    suspender.set_stack(target_stack.get());
    // The active stack is updated in {Isolate::switch_stacks}.
    isolate.isolate_data_mut().set_active_suspender(suspender.deref());
    target_stack.set_index(isolate.wasm_stacks().size());
    isolate
        .wasm_stacks()
        .emplace_back_with_arg::<unique_ptr<StackMemory, default_delete<StackMemory>>, _>(target_stack.p());
    // Stack limit will be updated in WasmReturnPromiseOnSuspendAsm builtin.
    TaggedObject::from_tagged_impl(suspender.deref().base.base)
}

pub unsafe fn get_wasm_frame_count(isolate: Ptr<Isolate>, suspender: Tagged<WasmSuspenderObject>) -> i32 {
    let mut count: i32 = 0;
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !it.done() {
            let frame = it.frame();
            if frame.is_wasm() {
                let wasm_frame = WasmFrame::cast(frame);
                rt::temp!(t, FrameSummaries);
                count = count.wrapping_add(
                    ({
                        wasm_frame.summarize(t.p(), AllowAllocation::new(true));
                        t.live()
                    })
                    .size(),
                );
            // DCHECK(suspender_contains_frame);
            } else if frame.is_javascript() {
                // By construction, the first JS frame must be the JSPI entry point and is
                // outside of the captured stack. Stop the count.
                // DCHECK(!suspender_contains_frame);
                break;
            }
            it.advance();
        }
    }
    count
}

pub unsafe fn runtime_wasm_suspended(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_suspended_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_suspended_impl(args: RuntimeArgumentsWithoutHandles, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let awaited_promise =
        <DirectHandle<JSPromise>>::with_object(cast::<JSPromise, Object, _, Tagged<JSPromise>>(args.index(0)), isolate);
    let suspender = <DirectHandle<WasmSuspenderObject>>::with_object(
        trusted_cast::<WasmSuspenderObject, Object, _, Tagged<WasmSuspenderObject>>(args.index(1)),
        isolate,
    );
    let throwaway = <DirectHandle<JSPromise>>::from_handle(isolate.factory().new_js_promise_without_hook());
    let skip_frame_count = get_wasm_frame_count(isolate, suspender.deref());
    isolate.on_async_function_suspended(throwaway, awaited_promise, skip_frame_count);
    throwaway.set_has_handler(true);
    if isolate.debug().is_active() {
        let promise_obj = TaggedObject::from_tagged_impl(suspender.promise().base.base);
        if is_js_promise(promise_obj) {
            let outer_promise = <DirectHandle<JSPromise>>::with_object(
                cast::<JSPromise, Object, _, Tagged<JSPromise>>(promise_obj),
                isolate,
            );
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_promise(throwaway),
                DirectHandle::from_handle_symbol(isolate.factory().promise_handled_by_symbol()),
                DirectHandle::from_direct_handle_js_promise(outer_promise),
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError),
            )
            .check();
        }
    }
    TaggedObject::from_tagged_impl(throwaway.deref().base.base)
}

/// Helper function needed for the stress stack switching mode.
/// This is a runtime function to avoid writing trusted space memory from
/// generated code.
pub unsafe fn runtime_clear_wasm_suspender_resume_field(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Helper function needed for the stress stack switching mode.
    // This is a runtime function to avoid writing trusted space memory from
    // generated code.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_clear_wasm_suspender_resume_field_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_wasm_suspender_resume_field_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // Should only be used in stress stack switching mode.
    check_3!(V8_FLAGS.stress_wasm_stack_switching, c"v8_flags.stress_wasm_stack_switching");
    // DCHECK_EQ(1, args.length());
    let suspender = trusted_cast::<WasmSuspenderObject, Object, _, Tagged<WasmSuspenderObject>>(args.index(0));
    suspender.set_resume(
        TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup {
    pub base: Decoder,
    pub isolate: Ptr<Isolate>,
    pub method_wrapper: DirectHandle<SharedFunctionInfo>,
}

rt::derives!(PrototypesSetup, base: Decoder);

impl PrototypesSetup {
    #[inline]
    pub unsafe fn destroy(&self) { Decoder::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupMethod {
    pub kind: PrototypesSetupMethodKind,
    pub is_static: bool,
    pub name: Vector<u8>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrototypesSetupMethodKind {
    Method = 0,
    Getter = 1,
    Setter = 2,
}

impl PrototypesSetupMethodKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Setter as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl PrototypesSetup {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, data: Vector<u8>) {
        *self.p().cast::<Decoder>().m() = Decoder::new(data, 0);
        self.m().vptr = Ptr::new(rt::table!(PROTOTYPES_SETUP_VTABLE));
        self.m().isolate = isolate;
        self.m().method_wrapper = <DirectHandle<SharedFunctionInfo>>::new();
        // kLength == 0 may look weird, but it's what you'd get for
        // function wrapper(...args) { return wasm_func(this, ...args); }.
        self.m().method_wrapper = <DirectHandle<SharedFunctionInfo>>::from_handle(
            self.isolate.factory().new_shared_function_info_for_builtin(
                MaybeDirectHandle::new(),
                builtin::WasmMethodWrapper,
                PROTOTYPES_SETUP_LENGTH,
                DONT_ADAPT,
                FunctionKind::NormalFunction,
            ),
        );
        self.method_wrapper.set_native(true);
        self.method_wrapper.set_language_mode(LanguageMode::Strict);
    }
}

/// kLength == 0 may look weird, but it's what you'd get for
/// function wrapper(...args) { return wasm_func(this, ...args); }.
pub const PROTOTYPES_SETUP_LENGTH: i32 = 0;

impl PrototypesSetup {
    #[inline]
    pub unsafe fn read_utf8_string(&self, bytes: Vector<u8>) -> MaybeDirectHandle<String> {
        let mut result = <DirectHandle<String>>::new();
        if !self
            .isolate()
            .factory()
            .new_string_from_utf8_u8(bytes, Utf8Variant::Utf8, AllocationType::Young)
            .to_handle_direct_handle(result.p())
        {
            rt::dcheck!(self.isolate().has_exception());
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(self.isolate().factory().internalize_string_direct_handle_string(result))
    }

    #[inline]
    pub unsafe fn setup_prototypes(&self, constructors: DirectHandle<Object, Handle<Object>>) -> TaggedObject {
        let num_prototypes = self.consume_u32v(c"number of prototypes".p());
        let for_with_handle_isolate = self.isolate();
        let mut proto_index: u32 = 0;
        let mut should_exit = !(proto_index < num_prototypes && self.ok());
        let mut for_with_handle_limit = proto_index.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
                while proto_index < num_prototypes
                    && self.ok()
                    && (proto_index < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    // We have to support {null} prototypes until we try to do something
                    // with them. To avoid needing casts all over the following code, we
                    // handle that edge case separately: {prototype.is_null()} (i.e. empty
                    // handle) usually means "error", *unless* {prototype_is_null = true},
                    // in which case it means "prototype is {null}".
                    let mut prototype_is_null = false;
                    let mut prototype = <DirectHandle<JSReceiver>>::new();
                    if !self.next_prototype(prototype_is_null.p()).to(prototype.p()) && !prototype_is_null {
                        rt::dcheck!(self.isolate().has_exception());
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                        );
                    }
                    let has_constructor = self.consume_u32v(c"constructor".p());
                    if !self.ok() {
                        break;
                    }
                    if has_constructor == 1 {
                        if prototype_is_null {
                            self.isolate().throw(
                                TaggedObject::from_tagged_impl(
                                    self.isolate()
                                        .factory()
                                        .new_type_error_with_2_args_internalized_string_null(
                                            MessageTemplate::NonObjectPropertyStoreWithProperty,
                                            self.isolate().factory().null_value(),
                                            self.isolate().factory().constructor_string(),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                        let mut constructor = <DirectHandle<JSFunction>>::new();
                        if !self.next_function().to(constructor.p()) {
                            rt::dcheck!(self.isolate().has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                        let name_length = self.consume_u32v(c"constructor name length".p());
                        if !self.ok() {
                            break;
                        }
                        let name_start = self.pc();
                        self.consume_bytes(name_length, c"skip".p());
                        if !self.ok() {
                            break;
                        }
                        let wrapped_constructor = self.install_constructor(
                            prototype,
                            constructor,
                            Vector::with_data(name_start, name_length as usize),
                            constructors,
                        );
                        if wrapped_constructor.is_null() {
                            rt::dcheck!(self.isolate().has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                        let num_statics = self.consume_u32v(c"number of statics".p());
                        if !self.ok() {
                            break;
                        }
                        if num_statics != 0 {
                            if num_statics as usize > MAX_CONFIGURE_ALL_STATIC_PROPERTIES {
                                self.isolate().throw(
                                    TaggedObject::from_tagged_impl(
                                        self.isolate()
                                            .factory()
                                            .new_range_error_with_args_string_handle(
                                                MessageTemplate::OutOfMemory,
                                                self.isolate().factory().new_string_from_ascii_checked(
                                                    c"too many constructor properties in configureAll".p(),
                                                    AllocationType::Young,
                                                ),
                                            )
                                            .deref()
                                            .base
                                            .base,
                                    ),
                                    Ptr::null(),
                                    false,
                                );
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                                );
                            }
                            self.to_dictionary_mode(
                                DirectHandle::from_direct_handle_js_function(wrapped_constructor),
                                num_statics as i32,
                            );
                            for _ in 0..num_statics {
                                let method = self.next_method(true);
                                if !self.ok() {
                                    break;
                                }
                                let mut function = <DirectHandle<JSFunction>>::new();
                                if !self.next_function().to(function.p())
                                    || !self.install_method(
                                        DirectHandle::from_direct_handle_js_function(wrapped_constructor),
                                        method,
                                        function,
                                    )
                                {
                                    rt::dcheck!(self.isolate().has_exception());
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                                    );
                                }
                            }
                            if !self.ok() {
                                break;
                            }
                        }
                    } else if has_constructor > 1 {
                        // Contrary to other uses of the Decoder, the built-in offset reporting
                        // is not usable here, so we have to hand-roll it.
                        self.errorf_u32_with_2_args_2(
                            0,
                            c"invalid constructor count %d at data+%u".p(),
                            has_constructor,
                            self.pc_offset().wrapping_sub(1),
                        );
                        break;
                    }
                    let num_methods = self.consume_u32v(c"number of methods".p());
                    if !self.ok() {
                        break;
                    }
                    if num_methods as usize > MAX_CONFIGURE_ALL_METHODS {
                        self.isolate().throw(
                            TaggedObject::from_tagged_impl(
                                self.isolate()
                                    .factory()
                                    .new_range_error_with_args_string_handle(
                                        MessageTemplate::OutOfMemory,
                                        self.isolate().factory().new_string_from_ascii_checked(
                                            c"too many methods in configureAll".p(),
                                            AllocationType::Young,
                                        ),
                                    )
                                    .deref()
                                    .base
                                    .base,
                            ),
                            Ptr::null(),
                            false,
                        );
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                        );
                    }
                    // Important: installing {constructor} on {constructors} can invoke
                    // user code. Only determine fast path eligibility and invalidate
                    // prototype chains after that.
                    let mut fast_path = false;
                    let mut dictionary = <DirectHandle<NameDictionary>>::new();
                    if !prototype_is_null {
                        // DCHECK_IMPLIES(is_js_object(*prototype), Cast<JSObject>(prototype)->map()->is_prototype_map());
                        if num_methods > 0 && is_js_object_heap_object(prototype.deref().base) {
                            let proto = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(prototype);
                            self.to_dictionary_mode(proto, num_methods as i32);
                            let map = proto.map();
                            if map.instance_type() == instance_types::JS_OBJECT_TYPE {
                                // JS_OBJECT_TYPE implies no access checks or interceptors.
                                // DCHECK(!map->is_access_check_needed());
                                // DCHECK(!map->has_indexed_interceptor());
                                // DCHECK(!map->has_named_interceptor());
                                // DCHECK(!is_js_global_object(*proto));
                                // DCHECK(map->is_dictionary_map());
                                dictionary = direct_handle_tagged::<NameDictionary, _, Handle_2<NameDictionary>>(
                                    proto.property_dictionary(),
                                    self.isolate,
                                );
                                if map.is_extensible() && dictionary.number_of_elements() == 0 {
                                    // Prepare the fast path by invalidating any ICs that might
                                    // already rely on this prototype.
                                    JSObject::invalidate_prototype_chains(map);
                                    fast_path = true;
                                }
                            }
                        }
                    } else if num_methods > 0 {
                        rt::dcheck!(prototype_is_null);
                        self.isolate().throw(
                            TaggedObject::from_tagged_impl(
                                self.isolate()
                                    .factory()
                                    .new_type_error_with_2_args_internalized_string_null(
                                        MessageTemplate::NonObjectPropertyStoreWithProperty,
                                        self.isolate().factory().null_value(),
                                        self.isolate().factory().constructor_string(),
                                    )
                                    .deref()
                                    .base
                                    .base,
                            ),
                            Ptr::null(),
                            false,
                        );
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                        );
                    }
                    let mut last_name = Vector::<u8>::new();
                    let mut getter = <DirectHandle<JSFunction>>::new();
                    let mut setter = <DirectHandle<JSFunction>>::new();
                    for _ in 0..num_methods {
                        let method = self.next_method(false);
                        if !self.ok() {
                            break;
                        }
                        let mut function = <DirectHandle<JSFunction>>::new();
                        if !self.next_function().to(function.p()) {
                            rt::dcheck!(self.isolate().has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                        // Wrap the function to pass the JS receiver as first Wasm param.
                        let context = self.isolate.factory().new_builtin_context(
                            DirectHandle::from_handle(self.isolate.native_context()),
                            METHOD_WRAPPER_CONTEXT_LENGTH,
                        );
                        context.set_no_cell(
                            METHOD_WRAPPER_CONTEXT_SLOT,
                            TaggedObject::from_tagged_impl(function.deref().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        {
                            rt::local!(t = JSFunctionBuilder::construct(self.isolate, self.method_wrapper(), context));
                            function = <DirectHandle<JSFunction>>::from_handle(
                                t.set_map(DirectHandle::from_handle(
                                    self.isolate.function_with_readonly_prototype_map(),
                                ))
                                .build(),
                            );
                        }
                        // For nicer stack traces, we could call
                        //   JSFunction::set_name(..., function, name, ...);
                        // here, but that would have a performance cost, so for now we choose
                        // to hide the wrappers on stack traces instead.
                        // Note to our future selves: if we wanted names, the most performant
                        // way would likely be to add a pre-created
                        //   function_with_NAME_AND_readonly_prototype_map
                        // and use that for these wrappers, to avoid needing individual SFIs
                        // for storing their names.

                        if fast_path {
                            let bailout = self.may_be_array_index(method.name);
                            // If we have pending accessors, and we're moving on to something
                            // else, install them now.
                            if (!getter.is_null() || !setter.is_null())
                                && (!method.name.eq_vector(last_name)
                                    || matches!(method.kind, PrototypesSetupMethodKind::Method)
                                    || bailout)
                            {
                                if !self
                                    .fast_path_add_accessor_property(prototype, dictionary, last_name, getter, setter)
                                    .to_handle(dictionary.p())
                                {
                                    rt::dcheck!(self.isolate().has_exception());
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                                    );
                                }
                                getter = <DirectHandle<JSFunction>>::new();
                                setter = <DirectHandle<JSFunction>>::new();
                            }
                            if bailout {
                                fast_path = false;
                                prototype.set_properties(TaggedUnion::from_tagged(dictionary.deref()));
                                if !self.install_method(prototype, method, function) {
                                    rt::dcheck!(self.isolate().has_exception());
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                                    );
                                }
                                continue;
                            }
                            if matches!(method.kind, PrototypesSetupMethodKind::Method) {
                                if !self
                                    .fast_path_add_data_property(
                                        prototype,
                                        dictionary,
                                        method.name,
                                        DirectHandle::from_direct_handle_js_function(function),
                                    )
                                    .to_handle(dictionary.p())
                                {
                                    rt::dcheck!(self.isolate().has_exception());
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                                    );
                                }
                            } else if matches!(method.kind, PrototypesSetupMethodKind::Getter) {
                                getter = function;
                                last_name = method.name;
                            } else if matches!(method.kind, PrototypesSetupMethodKind::Setter) {
                                setter = function;
                                last_name = method.name;
                            }
                        } else if !self.install_method(prototype, method, function) {
                            rt::dcheck!(self.isolate().has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                    }
                    // If we used the fast path, then the extended property dictionary
                    // hasn't been installed yet, and we may still have pending accessors.
                    if fast_path {
                        if !getter.is_null() || !setter.is_null() {
                            if !self
                                .fast_path_add_accessor_property(prototype, dictionary, last_name, getter, setter)
                                .to_handle(dictionary.p())
                            {
                                rt::dcheck!(self.isolate().has_exception());
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                                );
                            }
                        }
                        prototype.set_properties(TaggedUnion::from_tagged(dictionary.deref()));
                    }
                    if !self.ok() {
                        break;
                    }
                    let parent_idx_offset = self.pc_offset();
                    let parent_idx = self.consume_i32v(c"parentidx".p());
                    if !self.ok() {
                        break;
                    }
                    if parent_idx >= 0 && (parent_idx as u32) < proto_index {
                        if prototype_is_null {
                            self.isolate().throw(
                                TaggedObject::from_tagged_impl(
                                    self.isolate()
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::CalledOnNullOrUndefined,
                                            self.isolate().factory().new_string_from_ascii_checked(
                                                c"Object.setPrototypeOf".p(),
                                                AllocationType::Young,
                                            ),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                        // Previous entries in the prototypes array may have been overwritten
                        // since we last saw them, so we cannot make any assumptions about them.
                        let parent = self.prototype_by_index(parent_idx as u32);
                        if !JSReceiver::set_prototype(
                            self.isolate(),
                            prototype,
                            parent,
                            true,
                            ShouldThrow::ThrowOnError,
                        )
                        .from_maybe(Ptr::to(&mut false))
                        {
                            rt::dcheck!(self.isolate().has_exception());
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).exception().base.base.base,
                            );
                        }
                    } else if parent_idx == -1 {
                        // No parent requested.
                    } else {
                        self.errorf_u32_i32_str(
                            0,
                            c"invalid parentidx %d at data+%u".p(),
                            parent_idx,
                            parent_idx_offset,
                        );
                        break;
                    }
                    proto_index += 1;
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
        if self.has_more_functions() {
            self.error_with_msg(c"unconsumed functions".p());
        }
        if self.has_more_prototypes() {
            self.error_with_msg(c"unconsumed prototypes".p());
        }
        if self.more() {
            self.error_with_msg(c"unconsumed data".p());
        }
        if !self.ok() {
            let message = <DirectHandle<String>>::from_handle(
                self.isolate()
                    .factory()
                    .new_string_from_utf8(self.error().message().to_basic_string_view(), AllocationType::Young)
                    .to_handle_checked(),
            );
            let error = <DirectHandle<JSObject>>::from_handle(self.isolate().factory().new_error_js_function_string(
                DirectHandle::from_handle(self.isolate().wasm_runtime_error_function()),
                message,
                DirectHandle::new(),
            ));
            return self.isolate().throw(TaggedObject::from_tagged_impl(error.deref().base.base), Ptr::null(), false);
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base)
    }

    #[inline]
    pub unsafe fn next_method(&self, is_static: bool) -> PrototypesSetupMethod {
        let kind = self.consume_u8(c"kind".p());
        if kind > 2 {
            self.errorf_u32_u8_u32(0, c"invalid method kind %u at data+%u".p(), kind, self.pc_offset().wrapping_sub(1));
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: Vector::new(),
            };
        }
        let name_length = self.consume_u32v(c"name length".p());
        if !self.ok() {
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: Vector::new(),
            };
        }
        let name_start = self.pc();
        self.consume_bytes(name_length, c"skip".p());
        if !self.ok() {
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: Vector::new(),
            };
        }
        PrototypesSetupMethod {
            kind: PrototypesSetupMethodKind::from_raw(kind),
            is_static,
            name: Vector::with_data(name_start, name_length as usize),
        }
    }

    #[inline]
    pub unsafe fn next_function(&self) -> MaybeDirectHandle<JSFunction> {
        let maybe_func = self.next_function_internal();
        if maybe_func.is_null() {
            throw_wasm_error(self.isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
            return MaybeDirectHandle::new();
        }
        // TODO(jkummerow): Can we tighten the spec to require non-nullable arrays?
        if is_wasm_null(maybe_func.deref_object()) {
            throw_wasm_error(self.isolate, MessageTemplate::WasmTrapNullFunc, initializer_list::new());
            return MaybeDirectHandle::new();
        }
        let funcref = cast::<WasmFuncRef, Object, _, DirectHandle<WasmFuncRef>>(maybe_func);
        let internal_function = <DirectHandle<WasmInternalFunction>>::with_object(
            funcref.internal(IsolateForSandbox::from_isolate(self.isolate)),
            self.isolate,
        );
        MaybeDirectHandle::from_direct_handle(cast::<JSFunction, JSFunction, _, DirectHandle<JSFunction>>(
            WasmInternalFunction::get_or_create_external(internal_function),
        ))
    }

    #[inline]
    pub unsafe fn next_prototype(&self, value_was_null: Ptr<bool>) -> MaybeDirectHandle<JSReceiver> {
        let maybe_proto = self.next_prototype_internal();
        if maybe_proto.is_null() {
            throw_wasm_error(self.isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
            return MaybeDirectHandle::new();
        }
        if is_heap_object(maybe_proto.deref_object()) {
            let heap_proto = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(maybe_proto);
            if is_js_object_heap_object(heap_proto.deref_heap_object()) {
                let proto = cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(heap_proto);
                if !proto.map().is_prototype_map() {
                    // Important for correctness: switch to a non-shared map before
                    // installing a constructor or methods.
                    // Important for performance: switch to dictionary mode.
                    JSObject::optimize_as_prototype(proto, true);
                }
                return MaybeDirectHandle::from_direct_handle_js_object(proto);
            }
            if is_js_receiver_heap_object(heap_proto.deref_heap_object()) {
                return MaybeDirectHandle::from_direct_handle(cast::<
                    JSReceiver,
                    HeapObject,
                    _,
                    DirectHandle<JSReceiver>,
                >(heap_proto));
            }
            if is_null(heap_proto.deref_heap_object()) {
                *value_was_null.m() = true;
                return MaybeDirectHandle::new();
            }
        }
        self.isolate.throw(
            TaggedObject::from_tagged_impl(
                self.isolate
                    .factory()
                    .new_type_error_with_args_object_direct_handle(MessageTemplate::ProtoObjectOrNull, maybe_proto)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        MaybeDirectHandle::new()
    }

    /// Adding multiple properties is more efficient when the prototype
    /// object is in dictionary mode. ICs will transition it back to
    /// "fast" (but slow to modify) properties.
    #[inline]
    pub unsafe fn to_dictionary_mode(&self, object: DirectHandle<JSObject>, num_properties: i32) {
        if !object.has_fast_properties() {
            return;
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            return;
        }
        JSObject::normalize_properties(
            self.isolate,
            cast::<JSObject, JSObject, _, _>(object),
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            num_properties,
            c"Wasm prototype setup".p(),
        );
    }

    #[inline]
    pub unsafe fn install_method(
        &self,
        receiver: DirectHandle<JSReceiver>,
        method: PrototypesSetupMethod,
        function: DirectHandle<JSFunction>,
    ) -> bool {
        let mut name = <DirectHandle<String>>::new();
        if !self.read_utf8_string(method.name).to(name.p()) {
            return false;
        }
        let mut prop = PropertyDescriptor::new();
        prop.set_enumerable(false);
        prop.set_configurable(true);
        if matches!(method.kind, PrototypesSetupMethodKind::Method) {
            prop.set_writable(true);
            prop.set_value(DirectHandle::from_direct_handle_js_function(function));
        } else if matches!(method.kind, PrototypesSetupMethodKind::Getter) {
            prop.set_get(DirectHandle::from_direct_handle_js_function(function));
        } else if matches!(method.kind, PrototypesSetupMethodKind::Setter) {
            prop.set_set(DirectHandle::from_direct_handle_js_function(function));
        } else {
            // Ruled out by validation.
            unreachable!();
        }
        JSReceiver::define_own_property(
            self.isolate,
            receiver,
            DirectHandle::from_direct_handle(name),
            prop.p(),
            just(ShouldThrow::ThrowOnError),
        )
        .from_maybe(Ptr::to(&mut false))
    }

    /// Returns the wrapped constructor on success.
    #[inline]
    pub unsafe fn install_constructor(
        &self,
        prototype: DirectHandle<JSReceiver>,
        wasm_function: DirectHandle<JSFunction>,
        name_vec: Vector<u8>,
        all_constructors: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSFunction> {
        let mut name = <DirectHandle<String>>::new();
        if !self.read_utf8_string(name_vec).to(name.p()) {
            return DirectHandle::new();
        }
        if !is_js_receiver(all_constructors.deref_object()) {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate
                        .factory()
                        .new_type_error_with_2_args_string_direct_handle_object(
                            MessageTemplate::NonObjectPropertyStoreWithProperty,
                            all_constructors,
                            name,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return DirectHandle::new();
        }
        let context = self.isolate.factory().new_builtin_context(
            DirectHandle::from_handle(self.isolate.native_context()),
            CONSTRUCTOR_FUNCTION_CONTEXT_LENGTH,
        );
        context.set_no_cell(
            CONSTRUCTOR_FUNCTION_CONTEXT_SLOT,
            TaggedObject::from_tagged_impl(wasm_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let code = builtin::WasmConstructorWrapper;
        let length = wasm_function.length();
        let sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(
            self.isolate.factory().new_shared_function_info_for_builtin(
                MaybeDirectHandle::from_direct_handle(name),
                code,
                length as i32,
                DONT_ADAPT,
                FunctionKind::NormalFunction,
            ),
        );
        sfi.set_native(true);
        sfi.set_language_mode(LanguageMode::Strict);
        let constructor: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct(self.isolate, sfi, context));
            <DirectHandle<JSFunction>>::from_handle(
                t.set_map(DirectHandle::from_handle(self.isolate.function_with_readonly_prototype_map())).build(),
            )
        };
        constructor.set_prototype_or_initial_map(
            TaggedUnionMapJSReceiver::from_tagged(prototype.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut constructor_prop = PropertyDescriptor::new();
        constructor_prop.set_enumerable(false);
        constructor_prop.set_configurable(true);
        constructor_prop.set_writable(true);
        constructor_prop.set_value(DirectHandle::from_direct_handle_js_function(constructor));
        if !JSReceiver::define_own_property(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(self.isolate.factory().constructor_string()),
            constructor_prop.p(),
            just(ShouldThrow::ThrowOnError),
        )
        .from_maybe(Ptr::to(&mut false))
        {
            return DirectHandle::new();
        }
        let mut prop = PropertyDescriptor::new();
        prop.set_enumerable(true);
        prop.set_configurable(true);
        prop.set_writable(true);
        prop.set_value(DirectHandle::from_direct_handle_js_function(constructor));
        if !JSReceiver::define_own_property(
            self.isolate,
            cast::<JSReceiver, Object, _, _>(all_constructors),
            DirectHandle::from_direct_handle(name),
            prop.p(),
            just(ShouldThrow::ThrowOnError),
        )
        .from_maybe(Ptr::to(&mut false))
        {
            return DirectHandle::new();
        }
        constructor
    }

    #[inline]
    pub unsafe fn may_be_array_index(&self, name: Vector<u8>) -> bool {
        // The fast path can't handle elements (i.e. names that are string
        // representations of array indices). To save time, we approximate
        // detection of such names by only looking at the first character.
        if name.size() == 0 {
            return false;
        }
        let first = *name.at(0) as i8;
        first >= b'0' as i8 && first <= b'9' as i8
    }

    /// This is not fully generic: it doesn't need to handle overwriting arbitrary
    /// properties, only those that the same fast path put there before.
    #[inline]
    pub unsafe fn fast_path_add_data_property(
        &self,
        receiver: DirectHandle<JSReceiver>,
        mut property_dictionary: DirectHandle<NameDictionary>,
        name_vec: Vector<u8>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<NameDictionary> {
        let mut name = <DirectHandle<String>>::new();
        if !self.read_utf8_string(name_vec).to(name.p()) {
            return MaybeDirectHandle::new();
        }
        let mut details = PropertyDetails::with_kind(PropertyKind::Data, DONT_ENUM, PropertyCellType::Constant, 0);
        let entry = property_dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(self.isolate, <DirectHandle<Name>>::from_direct_handle(name));
        if entry.is_found() {
            // This isn't expected to happen in practice, so from a performance
            // perspective it'd be fine to just bail out of the fast path; but the
            // code ends up being simpler if we just handle this and carry on.
            let old_details = property_dictionary.details_at_name_dictionary(entry);
            details = details.set_index(old_details.dictionary_index());
            details = details.set_cell_type(PropertyCellType::Mutable);
            property_dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
            property_dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return MaybeDirectHandle::from_direct_handle(property_dictionary);
        }
        rt::dcheck!(entry.is_not_found());
        if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
            { MAX_CAPACITY },
        >(
            self.isolate, property_dictionary, DirectHandle::from_direct_handle(name), value, details, Ptr::null()
        )
        .to_handle(property_dictionary.p())
        {
            return MaybeDirectHandle::new();
        }
        LookupIterator::update_protector_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle(name),
            MaybeDirectHandle::from_direct_handle_2(value),
            MaybeDirectHandle::new(),
        );
        if name.is_interesting::<Isolate>(self.isolate) {
            property_dictionary.set_may_have_interesting_properties(true);
        }
        MaybeDirectHandle::from_direct_handle(property_dictionary)
    }

    /// This is not fully generic: it doesn't need to handle overwriting arbitrary
    /// properties, only those that the same fast path put there before.
    #[inline]
    pub unsafe fn fast_path_add_accessor_property(
        &self,
        receiver: DirectHandle<JSReceiver>,
        mut property_dictionary: DirectHandle<NameDictionary>,
        name_vec: Vector<u8>,
        getter: DirectHandle<JSFunction>,
        setter: DirectHandle<JSFunction>,
    ) -> MaybeDirectHandle<NameDictionary> {
        let mut name = <DirectHandle<String>>::new();
        if !self.read_utf8_string(name_vec).to(name.p()) {
            return MaybeDirectHandle::new();
        }
        let mut details = PropertyDetails::with_kind(PropertyKind::Accessor, DONT_ENUM, PropertyCellType::Mutable, 0);
        let pair = <DirectHandle<AccessorPair>>::from_handle(self.isolate.factory().new_accessor_pair());
        if !getter.is_null() {
            pair.set_getter(
                TaggedObject::from_tagged_impl(getter.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if !setter.is_null() {
            pair.set_setter(
                TaggedObject::from_tagged_impl(setter.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let entry = property_dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(self.isolate, <DirectHandle<Name>>::from_direct_handle(name));
        if entry.is_found() {
            // This isn't expected to happen in practice, so from a performance
            // perspective it'd be fine to just bail out of the fast path; but the
            // code ends up being simpler if we just handle this and carry on.
            let old_details = property_dictionary.details_at_name_dictionary(entry);
            details = details.set_index(old_details.dictionary_index());
            // When setting only one accessor, keep the other if it's already present.
            if getter.is_null() || setter.is_null() {
                let old_value = property_dictionary.value_at(entry);
                if is_accessor_pair(old_value) {
                    let old_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(old_value);
                    if getter.is_null() && !is_null_object(old_pair.getter()) {
                        pair.set_getter(old_pair.getter(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                    if setter.is_null() && !is_null_object(old_pair.setter()) {
                        pair.set_setter(old_pair.setter(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                }
            }
            property_dictionary.details_at_put::<BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(entry, details);
            property_dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(entry, TaggedObject::from_tagged_impl(pair.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return MaybeDirectHandle::from_direct_handle(property_dictionary);
        }
        rt::dcheck!(entry.is_not_found());
        if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
            { MAX_CAPACITY },
        >(
            self.isolate,
            property_dictionary,
            DirectHandle::from_direct_handle(name),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair),
            details,
            Ptr::null(),
        )
        .to_handle(property_dictionary.p())
        {
            return MaybeDirectHandle::new();
        }
        LookupIterator::update_protector_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle(name),
            MaybeDirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            MaybeDirectHandle::new(),
        );
        if name.is_interesting::<Isolate>(self.isolate) {
            property_dictionary.set_may_have_interesting_properties(true);
        }
        MaybeDirectHandle::from_direct_handle(property_dictionary)
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn next_function_internal(&self) -> DirectHandle<Object, Handle<Object>> {
        ((*self.p().cast::<Ptr<PrototypesSetupVtable>>()).next_function_internal)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn has_more_functions(&self) -> bool {
        ((*self.p().cast::<Ptr<PrototypesSetupVtable>>()).has_more_functions)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn next_prototype_internal(&self) -> DirectHandle<Object, Handle<Object>> {
        ((*self.p().cast::<Ptr<PrototypesSetupVtable>>()).next_prototype_internal)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn has_more_prototypes(&self) -> bool {
        ((*self.p().cast::<Ptr<PrototypesSetupVtable>>()).has_more_prototypes)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn prototype_by_index(&self, index: u32) -> DirectHandle<Object, Handle<Object>> {
        ((*self.p().cast::<Ptr<PrototypesSetupVtable>>()).prototype_by_index)(self.p().raw(), index)
    }

    #[inline]
    pub unsafe fn method_wrapper(&self) -> DirectHandle<SharedFunctionInfo> { self.method_wrapper }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupVtable {
    pub destroy: unsafe fn(*mut PrototypesSetup),
    pub delete: unsafe fn(*mut PrototypesSetup),
    pub on_first_error: unsafe fn(*mut PrototypesSetup),
    pub next_function_internal: unsafe fn(*mut PrototypesSetup) -> DirectHandle<Object, Handle<Object>>,
    pub has_more_functions: unsafe fn(*mut PrototypesSetup) -> bool,
    pub next_prototype_internal: unsafe fn(*mut PrototypesSetup) -> DirectHandle<Object, Handle<Object>>,
    pub has_more_prototypes: unsafe fn(*mut PrototypesSetup) -> bool,
    pub prototype_by_index: unsafe fn(*mut PrototypesSetup, u32) -> DirectHandle<Object, Handle<Object>>,
}

pub static PROTOTYPES_SETUP_VTABLE: rt::Const<(rt::VTable<PrototypesSetupVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrototypesSetupVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
        next_function_internal: |p0| rt::pure_virtual(),
        has_more_functions: |p0| rt::pure_virtual(),
        next_prototype_internal: |p0| rt::pure_virtual(),
        has_more_prototypes: |p0| rt::pure_virtual(),
        prototype_by_index: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupArrays {
    pub base: PrototypesSetup,
    pub prototypes: DirectHandle<WasmArray>,
    pub functions: DirectHandle<WasmArray>,
    pub prototype_index: u32,
    pub function_index: u32,
}

rt::derives!(PrototypesSetupArrays, base: PrototypesSetup);

impl PrototypesSetupArrays {
    #[inline]
    pub unsafe fn destroy(&self) { PrototypesSetup::destroy(self); }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        data: Vector<u8>,
        prototypes: DirectHandle<WasmArray>,
        functions: DirectHandle<WasmArray>,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(PrototypesSetup),
            prototypes: rt::room!(DirectHandle<WasmArray>),
            functions: rt::room!(DirectHandle<WasmArray>),
            prototype_index: 0,
            function_index: 0,
        };
        PrototypesSetup::construct(&this, isolate, data);
        this.vptr = Ptr::new(rt::table!(PROTOTYPES_SETUP_ARRAYS_VTABLE));
        this.prototypes = prototypes;
        this.functions = functions;
        this.prototype_index = 0;
        this.function_index = 0;
        this
    }

    #[inline]
    pub unsafe fn next_function_internal(&self) -> DirectHandle<Object, Handle<Object>> {
        if self.function_index >= self.functions.length() {
            return DirectHandle::new();
        }
        WasmArray::get_element_isolate(self.isolate(), self.functions, {
            let v = self.function_index;
            self.m().function_index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn has_more_functions(&self) -> bool { self.function_index < self.functions.length() }

    #[inline]
    pub unsafe fn next_prototype_internal(&self) -> DirectHandle<Object, Handle<Object>> {
        if self.prototype_index >= self.prototypes.length() {
            return DirectHandle::new();
        }
        WasmArray::get_element_isolate(self.isolate(), self.prototypes, {
            let v = self.prototype_index;
            self.m().prototype_index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn has_more_prototypes(&self) -> bool { self.prototype_index < self.prototypes.length() }

    #[inline]
    // DCHECK_LT(index, prototypes->length());
    pub unsafe fn prototype_by_index(&self, index: u32) -> DirectHandle<Object, Handle<Object>> {
        WasmArray::get_element_isolate(self.isolate(), self.prototypes, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupArraysVtable {
    pub destroy: unsafe fn(*mut PrototypesSetupArrays),
    pub delete: unsafe fn(*mut PrototypesSetupArrays),
    pub on_first_error: unsafe fn(*mut PrototypesSetupArrays),
    pub next_function_internal: unsafe fn(*mut PrototypesSetupArrays) -> DirectHandle<Object, Handle<Object>>,
    pub has_more_functions: unsafe fn(*mut PrototypesSetupArrays) -> bool,
    pub next_prototype_internal: unsafe fn(*mut PrototypesSetupArrays) -> DirectHandle<Object, Handle<Object>>,
    pub has_more_prototypes: unsafe fn(*mut PrototypesSetupArrays) -> bool,
    pub prototype_by_index: unsafe fn(*mut PrototypesSetupArrays, u32) -> DirectHandle<Object, Handle<Object>>,
}

impl rt::Destroy for PrototypesSetupArrays {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypesSetupArrays) { PrototypesSetupArrays::destroy(&*this) }
}

pub static PROTOTYPES_SETUP_ARRAYS_VTABLE: rt::Const<(rt::VTable<PrototypesSetupArraysVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrototypesSetupArraysVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
            next_function_internal: |p0| unsafe { (*p0).next_function_internal() },
            has_more_functions: |p0| unsafe { (*p0).has_more_functions() },
            next_prototype_internal: |p0| unsafe { (*p0).next_prototype_internal() },
            has_more_prototypes: |p0| unsafe { (*p0).has_more_prototypes() },
            prototype_by_index: |p0, p1| unsafe { (*p0).prototype_by_index(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupSections {
    pub base: PrototypesSetup,
    pub prototypes: DirectHandle<FixedArray>,
    pub functions: DirectHandle<FixedArray>,
    pub prototype_start_index: u32,
    pub prototype_index: u32,
    pub prototypes_end: u32,
    pub function_index: u32,
    pub functions_end: u32,
}

rt::derives!(PrototypesSetupSections, base: PrototypesSetup);

impl PrototypesSetupSections {
    #[inline]
    pub unsafe fn destroy(&self) { PrototypesSetup::destroy(self); }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        data: Vector<u8>,
        prototypes: DirectHandle<FixedArray>,
        prototypes_start_index: u32,
        prototypes_length: u32,
        functions: DirectHandle<FixedArray>,
        functions_start_index: u32,
        functions_length: u32,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(PrototypesSetup),
            prototypes: rt::room!(DirectHandle<FixedArray>),
            functions: rt::room!(DirectHandle<FixedArray>),
            prototype_start_index: 0,
            prototype_index: 0,
            prototypes_end: 0,
            function_index: 0,
            functions_end: 0,
        };
        PrototypesSetup::construct(&this, isolate, data);
        this.vptr = Ptr::new(rt::table!(PROTOTYPES_SETUP_SECTIONS_VTABLE));
        this.prototypes = prototypes;
        this.functions = functions;
        this.prototype_start_index = prototypes_start_index;
        this.prototype_index = prototypes_start_index;
        this.prototypes_end = prototypes_start_index.wrapping_add(prototypes_length);
        this.function_index = functions_start_index;
        this.functions_end = functions_start_index.wrapping_add(functions_length);
        this
    }

    #[inline]
    pub unsafe fn next_function_internal(&self) -> DirectHandle<Object, Handle<Object>> {
        if self.function_index >= self.functions_end {
            return DirectHandle::new();
        }
        direct_handle_tagged::<Object, _, Handle<Object>>(
            self.functions.get({
                let v = self.function_index;
                self.m().function_index = v.wrapping_add(1);
                v
            }),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn has_more_functions(&self) -> bool { self.function_index < self.functions_end }

    #[inline]
    pub unsafe fn next_prototype_internal(&self) -> DirectHandle<Object, Handle<Object>> {
        if self.prototype_index >= self.prototypes_end {
            return DirectHandle::new();
        }
        direct_handle_tagged::<Object, _, Handle<Object>>(
            self.prototypes.get({
                let v = self.prototype_index;
                self.m().prototype_index = v.wrapping_add(1);
                v
            }),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn has_more_prototypes(&self) -> bool { self.prototype_index < self.prototypes_end }

    #[inline]
    pub unsafe fn prototype_by_index(&self, mut index: u32) -> DirectHandle<Object, Handle<Object>> {
        index = index.wrapping_add(self.prototype_start_index);
        rt::dcheck!(index < self.prototypes_end);
        direct_handle_tagged(self.prototypes.get(index), self.isolate())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupSectionsVtable {
    pub destroy: unsafe fn(*mut PrototypesSetupSections),
    pub delete: unsafe fn(*mut PrototypesSetupSections),
    pub on_first_error: unsafe fn(*mut PrototypesSetupSections),
    pub next_function_internal: unsafe fn(*mut PrototypesSetupSections) -> DirectHandle<Object, Handle<Object>>,
    pub has_more_functions: unsafe fn(*mut PrototypesSetupSections) -> bool,
    pub next_prototype_internal: unsafe fn(*mut PrototypesSetupSections) -> DirectHandle<Object, Handle<Object>>,
    pub has_more_prototypes: unsafe fn(*mut PrototypesSetupSections) -> bool,
    pub prototype_by_index: unsafe fn(*mut PrototypesSetupSections, u32) -> DirectHandle<Object, Handle<Object>>,
}

impl rt::Destroy for PrototypesSetupSections {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypesSetupSections) { PrototypesSetupSections::destroy(&*this) }
}

pub static PROTOTYPES_SETUP_SECTIONS_VTABLE: rt::Const<(rt::VTable<PrototypesSetupSectionsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrototypesSetupSectionsVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
            next_function_internal: |p0| unsafe { (*p0).next_function_internal() },
            has_more_functions: |p0| unsafe { (*p0).has_more_functions() },
            next_prototype_internal: |p0| unsafe { (*p0).next_prototype_internal() },
            has_more_prototypes: |p0| unsafe { (*p0).has_more_prototypes() },
            prototype_by_index: |p0, p1| unsafe { (*p0).prototype_by_index(p1) },
        },
    },));

pub unsafe fn get_element_segment(
    isolate: Ptr<Isolate>,
    instance: DirectHandle<WasmTrustedInstanceData>,
    segment_index: u32,
) -> MaybeDirectHandle<FixedArray> {
    let segment_raw = instance.element_segments().get(segment_index);
    if is_fixed_array(segment_raw) {
        return MaybeDirectHandle::with_object::<_, Handle_2<FixedArray>>(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(segment_raw),
            isolate,
        );
    }
    let opt_error = initialize_element_segment(isolate, instance, segment_index, PrecreateExternal::PrecreateExternal);
    if opt_error.has_value() {
        throw_wasm_error(isolate, *opt_error.value_mut(), initializer_list::new());
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::with_object::<_, Handle_2<FixedArray>>(
        cast::<FixedArray, Object, _, Tagged<FixedArray>>(instance.element_segments().get(segment_index)),
        isolate,
    )
}

/// Returns the canonical rtt map at `index`, or an arbitrary non-map value if
/// the weak slot is cleared or was never set.
pub unsafe fn canonical_rtt_map(isolate: Ptr<Isolate>, index: u32) -> TaggedObject {
    // Slots hold a weak Map, undefined, or a cleared reference; never a Smi.
    TaggedObject::from_tagged_impl(
        make_strong_union::<HeapObject, HeapObject, TaggedHeapObject>(cast::<HeapObjectReference, MaybeObject, _, _>(
            isolate.heap_mut().wasm_canonical_rtts().get(index),
        ))
        .base,
    )
}

pub unsafe fn runtime_wasm_configure_all_prototypes(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_configure_all_prototypes_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_configure_all_prototypes_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let illegal_cast = MessageTemplate::WasmTrapIllegalCast;
    if !is_wasm_array(args.index(0)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    if !is_wasm_array(args.index(1)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    if !is_wasm_array(args.index(2)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    let prototypes =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(0)), isolate);
    let functions =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(1)), isolate);
    let data =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(2)), isolate);
    let constructors = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(3), isolate);
    let expected_prototypes_map =
        canonical_rtt_map(isolate, TypeCanonicalizer::PREDEFINED_ARRAY_EXTERN_REF_INDEX.index);
    let expected_functions_map = canonical_rtt_map(isolate, TypeCanonicalizer::PREDEFINED_ARRAY_FUNC_REF_INDEX.index);
    let expected_data_map = canonical_rtt_map(isolate, TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX.index);
    if prototypes.map().base.base.ne(expected_prototypes_map.base)
        || functions.map().base.base.ne(expected_functions_map.base)
        || data.map().base.base.ne(expected_data_map.base)
    {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    // Arrays on the heap can move on GC, so we create an immovable copy of
    // the data we'll need to decode.
    let length = data.length();
    rt::scoped!(UniqueArray<u8>, immovable_data = UniqueArray::<u8>::new());
    if length != 0 {
        rt::object!(
            UniqueArray<u8>,
            t = unique_copy_of_with_size::<u8>(Ptr::new(data.element_address(0) as *mut u8), length as usize)
        );
        immovable_data.assign(t);
    }
    rt::scoped!(
        PrototypesSetupArrays,
        decoder =
            PrototypesSetupArrays::new(isolate, Vector::from_span_2(immovable_data.as_span()), prototypes, functions)
    );
    decoder.setup_prototypes(constructors)
}

pub unsafe fn runtime_wasm_configure_all_prototypes_opt(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_configure_all_prototypes_opt_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_configure_all_prototypes_opt_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let stack_buffer = Ptr::new(args.index(0).ptr() as *mut u32);
    let constructors = DirectHandle::<Object, Handle<Object>>::with_object_object(args.index(1), isolate);
    let instance = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(2)),
        isolate,
    );
    let prototypes_start = *stack_buffer.add(0);
    let prototypes_length = *stack_buffer.add(1);
    let prototypes_segment_index = *stack_buffer.add(2);
    let functions_start = *stack_buffer.add(3);
    let functions_length = *stack_buffer.add(4);
    let functions_segment_index = *stack_buffer.add(5);
    let data_start = *stack_buffer.add(6);
    let data_length = *stack_buffer.add(7);
    let data_segment_index = *stack_buffer.add(8);
    let mut prototypes_segment = <DirectHandle<FixedArray>>::new();
    if !get_element_segment(isolate, instance, prototypes_segment_index).to_handle(prototypes_segment.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if !is_in_bounds_usize(
        prototypes_start as usize,
        prototypes_length as usize,
        *Ptr::to(&mut prototypes_segment.ulength()).value_move() as usize,
    ) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapElementSegmentOutOfBounds, initializer_list::new());
    }
    let mut functions_segment = <DirectHandle<FixedArray>>::new();
    if !get_element_segment(isolate, instance, functions_segment_index).to_handle(functions_segment.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if !is_in_bounds_usize(
        functions_start as usize,
        functions_length as usize,
        *Ptr::to(&mut functions_segment.ulength()).value_move() as usize,
    ) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapElementSegmentOutOfBounds, initializer_list::new());
    }
    let segment_source = instance.data_segments().get(data_segment_index);
    if !is_in_bounds_u32(data_start, data_length, segment_source.length()) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
    }
    let data = instance.native_module().wire_bytes().sub_vector(
        segment_source.offset().wrapping_add(data_start) as usize,
        segment_source.offset().wrapping_add(data_start).wrapping_add(data_length) as usize,
    );
    rt::scoped!(
        PrototypesSetupSections,
        decoder = PrototypesSetupSections::new(
            isolate,
            data,
            prototypes_segment,
            prototypes_start,
            prototypes_length,
            functions_segment,
            functions_start,
            functions_length
        )
    );
    decoder.setup_prototypes(constructors)
}

/// "Special" because the type must be in a recgroup of its own.
/// Used by "JS String Builtins".
pub unsafe fn runtime_wasm_cast_to_special_primitive_array(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // "Special" because the type must be in a recgroup of its own.
    // Used by "JS String Builtins".
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_cast_to_special_primitive_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_cast_to_special_primitive_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let bits = args.smi_value_at(1);
    let shared = args.smi_value_at(2);
    rt::dcheck!(bits == 8 || bits == 16);
    if args.index(0).eq(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapNullDereference, initializer_list::new());
    }
    let illegal_cast = MessageTemplate::WasmTrapIllegalCast;
    if !is_wasm_array(args.index(0)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    let obj = cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(0));
    let expected: CanonicalTypeIndex = if bits == 8 {
        if shared != 0 {
            TypeCanonicalizer::PREDEFINED_ARRAY_I8_SHARED_INDEX
        } else {
            TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX
        }
    } else if shared != 0 {
        TypeCanonicalizer::PREDEFINED_ARRAY_I16_SHARED_INDEX
    } else {
        TypeCanonicalizer::PREDEFINED_ARRAY_I16_INDEX
    };
    let expected_map = canonical_rtt_map(isolate, expected.index);
    // If the expected_map has been cleared or never even created, then there's
    // no chance of a match anyway.
    if obj.map().base.base.ne(expected_map.base) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    TaggedObject::from_tagged_impl(obj.base.base)
}

/// Returns the new string if the operation succeeds.  Otherwise throws an
/// exception and returns an empty result.
pub unsafe fn runtime_wasm_string_new_wtf8(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Returns the new string if the operation succeeds.  Otherwise throws an
    // exception and returns an empty result.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf8_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let memory = args.positive_smi_value_at(1);
    let config = UnicodeConfig::from_u32(args.positive_smi_value_at(2));
    let offset_double = args.number_value_at(3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size = number_to_uint32(args.index(4));
    let mem_size = trusted_instance_data.memory_size(memory);
    if !is_in_bounds_usize(offset, size as usize, mem_size) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    let bytes = Vector::with_data(trusted_instance_data.memory_base(memory).add(offset), size as usize);
    let result_string = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_string_from_utf8_u8_unicode_config(
        bytes,
        config,
        AllocationType::Young,
    ));
    if matches!(config.variant(), Utf8Variant::Utf8NoTrap) {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_try instruction should return null.
        if result_string.is_null() && !isolate.has_exception() {
            return TaggedObject::from_tagged_impl(isolate.factory().wasm_null().deref().base.base);
        }
        // Fall through in case of a valid result, and in case of a pending
        // exception because the requested string was too large.
    }
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !result_string.to_handle_string(result.p()) {
        rt::dcheck!(isolate.has_exception());
        let exception = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(isolate.exception()),
            isolate,
        );
        let uncatchable = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol());
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Ptr::to(&mut JSReceiver::has_property(it)).from_just_move() {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(isolate.factory().true_value()),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception() || is_termination_exception_object(isolate.exception()));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf8_array(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf8_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let config = UnicodeConfig::from_u32(args.positive_smi_value_at(0));
    let array =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(1)), isolate);
    let start = number_to_uint32(args.index(2));
    let end = number_to_uint32(args.index(3));
    let result_string = isolate.factory().new_string_from_utf8_wasm_array(array, start, end, config);
    if matches!(config.variant(), Utf8Variant::Utf8NoTrap) {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_array_try instruction should return null.
        if result_string.is_null() && !isolate.has_exception() {
            return TaggedObject::from_tagged_impl(isolate.factory().wasm_null().deref().base.base);
        }
        // Fall through in case of a valid result, and in case of a pending
        // exception because the requested string was too large.
    }
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !result_string.to_handle_string(result.p()) {
        rt::dcheck!(isolate.has_exception());
        let exception = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(isolate.exception()),
            isolate,
        );
        let uncatchable = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol());
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Ptr::to(&mut JSReceiver::has_property(it)).from_just_move() {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(isolate.factory().true_value()),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception() || is_termination_exception_object(isolate.exception()));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf16(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf16_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf16_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let memory = args.positive_smi_value_at(1);
    let offset_double = args.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size_in_codeunits = number_to_uint32(args.index(3));
    let config = UnicodeConfig::from_u32(args.positive_smi_value_at(4));
    let mem_size = trusted_instance_data.memory_size(memory);
    if size_in_codeunits > MAX_UINT32 / 2 || !is_in_bounds_usize(offset, (size_in_codeunits * 2) as usize, mem_size) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    if (offset & 1) != 0 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapUnalignedAccess, initializer_list::new());
    }
    let bytes = trusted_instance_data.memory_base(memory).add(offset);
    let codeunits = bytes.cast::<u16>();
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !isolate
        .factory()
        .new_string_from_two_byte_little_endian(Vector::with_data(codeunits, size_in_codeunits as usize), config)
        .to_handle_string(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        let exception = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(isolate.exception()),
            isolate,
        );
        let uncatchable = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol());
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Ptr::to(&mut JSReceiver::has_property(it)).from_just_move() {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(isolate.factory().true_value()),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception() || is_termination_exception_object(isolate.exception()));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf16_array(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf16_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf16_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(0)), isolate);
    let start = number_to_uint32(args.index(1));
    let end = number_to_uint32(args.index(2));
    let config = UnicodeConfig::from_u32(args.positive_smi_value_at(3));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if !isolate.factory().new_string_from_utf16(array, start, end, config).to_handle_string(result.p()) {
        rt::dcheck!(isolate.has_exception());
        let exception = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(isolate.exception()),
            isolate,
        );
        let uncatchable = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol());
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Ptr::to(&mut JSReceiver::has_property(it)).from_just_move() {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(isolate.factory().true_value()),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception() || is_termination_exception_object(isolate.exception()));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_substring(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_substring_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_substring_impl(args: RuntimeArgumentsWithoutHandles, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string =
        <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let start = args.positive_smi_value_at(1);
    let length = args.positive_smi_value_at(2);
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    TaggedObject::from_tagged_impl(isolate.factory().new_copied_substring(string, start, length).deref().base.base)
}

pub unsafe fn runtime_wasm_substring_shared(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_substring_shared_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_substring_shared_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let start = args.positive_smi_value_at(1);
    let length = args.positive_smi_value_at(2);
    // TSAN_ACQUIRE has been called in the Torque builtin.

    TaggedObject::from_tagged_impl(
        isolate.factory().new_copied_substring_shared(string, start, length).deref().base.base,
    )
}

/// Returns the new string if the operation succeeds.  Otherwise traps.
pub unsafe fn runtime_wasm_string_const(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Returns the new string if the operation succeeds.  Otherwise traps.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_const_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_const_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    const { assert!(V8_MAX_WASM_STRING_LITERALS - 0 <= Smi::MAX_VALUE as usize - 0) };
    let index = args.positive_smi_value_at(1);
    // DCHECK_LT(index, trusted_instance_data->module()->stringref_literals.size());
    let literal = trusted_instance_data.module().stringref_literals.index(index as usize);
    let module_bytes = trusted_instance_data.native_module().wire_bytes();
    let string_bytes = module_bytes.sub_vector(literal.source.offset() as usize, literal.source.end_offset() as usize);
    // TODO(12868): No need to re-validate WTF-8.  Also, result should be cached.
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_string_from_utf8_u8(string_bytes, Utf8Variant::Wtf8, AllocationType::Young)
            .to_handle_checked()
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_wasm_string_new_segment_wtf8(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_segment_wtf8_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_segment_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let segment_index = args.positive_smi_value_at(1);
    let offset = args.positive_smi_value_at(2);
    let length = args.positive_smi_value_at(3);
    let variant = Utf8Variant::from_raw(args.positive_smi_value_at(4) as u8);
    let segment_source = trusted_instance_data.data_segments().get(segment_index);
    if !is_in_bounds_u32(offset, length, segment_source.length()) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
    }
    let source = trusted_instance_data.native_module().wire_bytes().sub_vector(
        segment_source.offset().wrapping_add(offset) as usize,
        segment_source.offset().wrapping_add(offset).wrapping_add(length) as usize,
    );
    let result = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_string_from_utf8_u8(
        source,
        variant,
        AllocationType::Young,
    ));
    if matches!(variant, Utf8Variant::Utf8NoTrap) {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_array_try instruction should return null.
        // Only instructions from the stringref proposal can set variant
        // Utf8NoTrap, so WasmNull is appropriate here.
        if result.is_null() && !isolate.has_exception() {
            return TaggedObject::from_tagged_impl(isolate.factory().wasm_null().deref().base.base);
        }
        // Fall through in case of a valid result, and in case of a pending
        // exception because the requested string was too large.
    }
    return_result_or_failure_2!(isolate, result);
}

/// TODO(12868): Consider unifying with api.cc:String::utf8_length.
pub unsafe fn measure_wtf8_u8(wtf16: Vector<u8>) -> u32 {
    let mut previous = Utf16::NO_PREVIOUS_CHARACTER;
    let mut length: u32 = 0;
    // DCHECK(wtf16.size() <= String::MAX_LENGTH);
    for i in 0..wtf16.size() {
        let current = *wtf16.index(i) as i32;
        length = length.wrapping_add(Utf8::length(current as u32, previous));
        previous = current;
    }
    length
}

pub unsafe fn measure_wtf8_u16(wtf16: Vector<u16>) -> u32 {
    let mut previous = Utf16::NO_PREVIOUS_CHARACTER;
    let mut length: u32 = 0;
    // DCHECK(wtf16.size() <= String::MAX_LENGTH);
    for i in 0..wtf16.size() {
        let current = *wtf16.index(i) as i32;
        length = length.wrapping_add(Utf8::length(current as u32, previous));
        previous = current;
    }
    length
}

rt::forward!(Vector<u8> as MeasureWtf8: measure_wtf8(wtf16: Self) -> u32 = measure_wtf8_u8);
rt::forward!(Vector<u16> as MeasureWtf8: measure_wtf8(wtf16: Self) -> u32 = measure_wtf8_u16);

pub unsafe fn measure_wtf8_isolate(isolate: Ptr<Isolate>, mut string: DirectHandle<String>) -> u32 {
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
    rt::dcheck!(content.is_flat());
    if content.is_one_byte() {
        measure_wtf8_u8(content.to_one_byte_vector())
    } else {
        measure_wtf8_u16(content.to_uc16_vector())
    }
}

// DCHECK(wtf16.size() < std::numeric_limits<size_t>::max() / unibrow::Utf8::MAX8_BIT_CODE_UNIT_SIZE);
pub unsafe fn max_encoded_size(wtf16: Vector<u8>) -> usize {
    wtf16.size().wrapping_mul(Utf8::MAX8_BIT_CODE_UNIT_SIZE as usize)
}

rt::forward!(Vector<u8> as MaxEncodedSize: max_encoded_size(wtf16: Self) -> usize = max_encoded_size);

// DCHECK(wtf16.size() < std::numeric_limits<size_t>::max() / unibrow::Utf8::MAX16_BIT_CODE_UNIT_SIZE);
pub unsafe fn max_encoded_size_u16(wtf16: Vector<u16>) -> usize {
    wtf16.size().wrapping_mul(Utf8::MAX16_BIT_CODE_UNIT_SIZE as usize)
}

rt::forward!(Vector<u16> as MaxEncodedSize: max_encoded_size(wtf16: Self) -> usize = max_encoded_size_u16);

pub unsafe fn has_unpaired_surrogate(wtf16: Vector<u8>) -> bool { false }

rt::forward!(Vector<u8> as HasUnpairedSurrogate: has_unpaired_surrogate(wtf16: Self) -> bool = has_unpaired_surrogate);

pub unsafe fn has_unpaired_surrogate_u16(wtf16: Vector<u16>) -> bool {
    Utf16::has_unpaired_surrogate(wtf16.begin(), wtf16.size())
}

rt::forward!(Vector<u16> as HasUnpairedSurrogate: has_unpaired_surrogate(wtf16: Self) -> bool = has_unpaired_surrogate_u16);

pub trait MeasureWtf8: Sized {
    unsafe fn measure_wtf8(wtf16: Self) -> u32;
}

pub trait MaxEncodedSize: Sized {
    unsafe fn max_encoded_size(wtf16: Self) -> usize;
}

pub trait HasUnpairedSurrogate: Sized {
    unsafe fn has_unpaired_surrogate(wtf16: Self) -> bool;
}

pub unsafe fn encode_wtf8<T: Copy>(
    bytes: Vector<i8>,
    offset: usize,
    wtf16: Vector<T>,
    variant: Utf8Variant,
    message: Ptr<MessageTemplate>,
    out_of_bounds: MessageTemplate,
) -> i32
where
    Vector<T>: MaxEncodedSize + MeasureWtf8 + HasUnpairedSurrogate,
    Utf8: Encode<T>,
{
    // The first check is a quick estimate to decide whether the second check
    // is worth the computation.
    if !is_in_bounds_usize(offset, <Vector<T> as MaxEncodedSize>::max_encoded_size(wtf16), bytes.size())
        && !is_in_bounds_usize(offset, <Vector<T> as MeasureWtf8>::measure_wtf8(wtf16) as usize, bytes.size())
    {
        *message.m() = out_of_bounds;
        return -1;
    }
    let mut replace_invalid = false;
    match variant {
        Utf8Variant::Wtf8 => {}
        Utf8Variant::Utf8 => {
            if <Vector<T> as HasUnpairedSurrogate>::has_unpaired_surrogate(wtf16) {
                *message.m() = MessageTemplate::WasmTrapStringIsolatedSurrogate;
                return -1;
            }
        }
        Utf8Variant::LossyUtf8 => {
            replace_invalid = true;
        }
        _ => {
            unreachable!();
        }
    }
    let write_null = false;
    let result = <Utf8 as Encode<T>>::encode(
        wtf16,
        bytes.begin().add(offset),
        bytes.size().wrapping_sub(offset),
        write_null,
        replace_invalid,
    );
    // DCHECK_EQ(result.characters_processed, wtf16.size());
    // DCHECK_LE(result.bytes_written, MAX_INT);
    result.bytes_written as i32
}

pub trait Encode<Char>: Sized {
    unsafe fn encode(
        string: Vector<Char>,
        buffer: Ptr<i8>,
        capacity: usize,
        write_null: bool,
        replace_invalid_utf8: bool,
    ) -> EncodingResult;
}

pub unsafe fn encode_wtf8_isolate(
    isolate: Ptr<Isolate>,
    variant: Utf8Variant,
    mut string: DirectHandle<String>,
    get_writable_bytes: impl Fn(DisallowGarbageCollection) -> Vector<i8> + Copy,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> TaggedObject {
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let mut message = MessageTemplate::None;
    let written: i32 = {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
        let dst: Vector<i8> = get_writable_bytes(no_gc);
        if content.is_one_byte() {
            encode_wtf8(dst, offset, content.to_one_byte_vector(), variant, message.p(), out_of_bounds_message)
        } else {
            encode_wtf8(dst, offset, content.to_uc16_vector(), variant, message.p(), out_of_bounds_message)
        }
    };
    if written < 0 {
        // DCHECK_NE(message, MessageTemplate::kNone);
        return throw_wasm_error(isolate, message, initializer_list::new());
    }
    isolate.factory().new_number_from_int(written).deref().base
}

/// Used for storing the name of a string-constants imports module off the heap.
/// Defined here to be able to make use of the helper functions above.
pub unsafe fn to_utf8_lossy(isolate: Ptr<Isolate>, string: DirectHandle<String>, out: Ptr<string>) {
    let utf8_length = measure_wtf8_isolate(isolate, string);
    let no_gc = DisallowGarbageCollection::new();
    out.resize(utf8_length as usize);
    rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
    rt::dcheck!(content.is_flat());
    let error_cant_happen: Ptr<MessageTemplate> = Ptr::null();
    let oob_cant_happen = MessageTemplate::Invalid;
    if content.is_one_byte() {
        encode_wtf8(
            Vector::with_data(out.data_mut(), out.size()),
            0,
            content.to_one_byte_vector(),
            TO_UTF8_LOSSY_VARIANT,
            error_cant_happen,
            oob_cant_happen,
        );
    } else {
        encode_wtf8(
            Vector::with_data(out.data_mut(), out.size()),
            0,
            content.to_uc16_vector(),
            TO_UTF8_LOSSY_VARIANT,
            error_cant_happen,
            oob_cant_happen,
        );
    }
}

pub const TO_UTF8_LOSSY_VARIANT: Utf8Variant = Utf8Variant::LossyUtf8;

pub unsafe fn runtime_wasm_string_measure_utf8(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_measure_utf8_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_measure_utf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string =
        <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let length: u32 = {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
        rt::dcheck!(content.is_flat());
        if content.is_one_byte() {
            measure_wtf8_u8(content.to_one_byte_vector())
        } else {
            let code_units = content.to_uc16_vector();
            if Utf16::has_unpaired_surrogate(code_units.begin(), code_units.size()) {
                return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
            } else {
                measure_wtf8_u16(code_units)
            }
        }
    };
    isolate.factory().new_number_from_uint_young(length).deref().base
}

pub unsafe fn runtime_wasm_string_measure_wtf8(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_measure_wtf8_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_measure_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let length = measure_wtf8_isolate(isolate, string);
    isolate.factory().new_number_from_uint_young(length).deref().base
}

pub unsafe fn runtime_wasm_string_encode_wtf8(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf8_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let memory = args.positive_smi_value_at(1);
    let utf8_variant_value = args.positive_smi_value_at(2);
    let string = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(3)), isolate);
    let offset_double = args.number_value_at(4);
    let offset: usize = rt::f64_to_usize(offset_double);
    rt::dcheck!(utf8_variant_value <= Utf8Variant::LAST_UTF8_VARIANT as u32);
    let utf8_variant = Utf8Variant::from_raw(utf8_variant_value as u8);
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::<i8>::with_data(
            trusted_instance_data.memory_base(memory).cast(),
            trusted_instance_data.memory_size(memory),
        )
    };
    encode_wtf8_isolate(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        offset,
        MessageTemplate::WasmTrapMemOutOfBounds,
    )
}

#[cfg_attr(sanitizer, sanitize(thread = "off"))]
pub unsafe fn wasm_string_encode_wtf8_array_impl(
    isolate: Ptr<Isolate>,
    utf8_variant_value: u32,
    string: DirectHandle<String>,
    array: DirectHandle<WasmArray>,
    start: u32,
) -> TaggedObject {
    rt::dcheck!(utf8_variant_value <= Utf8Variant::LAST_UTF8_VARIANT as u32);
    let utf8_variant = Utf8Variant::from_raw(utf8_variant_value as u8);
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::<i8>::with_data(Ptr::new(array.element_address(0) as *mut i8), array.length() as usize)
    };
    encode_wtf8_isolate(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        start as usize,
        MessageTemplate::WasmTrapArrayOutOfBounds,
    )
}

pub unsafe fn runtime_wasm_string_encode_wtf8_array(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf8_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let utf8_variant_value = args.positive_smi_value_at(0);
    let string = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(1)), isolate);
    let array =
        <DirectHandle<WasmArray>>::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.index(2)), isolate);
    let start = number_to_uint32(args.index(3));
    wasm_string_encode_wtf8_array_impl(isolate, utf8_variant_value, string, array, start)
}

pub unsafe fn runtime_wasm_string_to_utf8_array(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_to_utf8_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_to_utf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let shared = args.smi_value_at(1);
    let length = measure_wtf8_isolate(isolate, string);
    let elem_size: i32 = 1;
    if length > WasmArray::max_length_u32(elem_size as u32) as u32 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayTooLarge, initializer_list::new());
    }
    rt::local!(initial_value = WasmValue::construct(0));
    let rtts = isolate.heap_mut().wasm_canonical_rtts();
    // This function can only get called from Wasm code, so we can safely assume
    // that the canonical RTT is still around.
    let map = <DirectHandle<Map>>::with_object(
        cast::<Map, HeapObject, _, Tagged<Map>>(
            rtts.get(if shared != 0 {
                TypeCanonicalizer::PREDEFINED_ARRAY_I8_SHARED_INDEX.index
            } else {
                TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX.index
            })
            .get_heap_object_assume_weak_weak(),
        ),
        isolate,
    );
    let allocation: AllocationType = if shared != 0 { AllocationType::SharedOld } else { AllocationType::Young };
    let array = isolate.factory().new_wasm_array(
        WASM_I8.to_value_type(),
        length,
        *initial_value,
        map,
        allocation,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::<i8>::with_data(Ptr::new(array.element_address(0) as *mut i8), length as usize)
    };
    encode_wtf8_isolate(isolate, Utf8Variant::LossyUtf8, string, get_writable_bytes, 0, MessageTemplate::None);
    // DCHECK(IsNumber(write_result) && Object::number_value(write_result) == length);
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

pub unsafe fn runtime_wasm_string_encode_wtf16(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf16_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf16_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(6, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let memory = args.positive_smi_value_at(1);
    let string = cast::<String, Object, _, Tagged<String>>(args.index(2));
    let offset_double = args.number_value_at(3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let start = args.positive_smi_value_at(4);
    let length = args.positive_smi_value_at(5);
    // DCHECK(base::is_in_bounds<uint32_t>(start, length, string->length()));
    let mem_size = trusted_instance_data.memory_size(memory);
    const { assert!(String::MAX_LENGTH as usize <= usize::MAX / size_of::<u16>()) };
    if !is_in_bounds_usize(offset, length as usize * size_of::<u16>(), mem_size) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    if (offset & 1) != 0 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapUnalignedAccess, initializer_list::new());
    }
    let dst = trusted_instance_data.memory_base(memory).add(offset).cast::<u16>();
    String::write_to_flat(string, dst, start, length);
    // Unused.
    TaggedObject::from_tagged_impl(Smi::zero().base)
}

pub unsafe fn runtime_wasm_string_as_wtf8(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_as_wtf8_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_as_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let wtf8_length = measure_wtf8_isolate(isolate, string);
    let array = <DirectHandle<ByteArray>>::from_handle(isolate.factory().new_byte_array(
        wtf8_length,
        AllocationType::Young,
        AllocationAlignment::TaggedAligned,
    ));
    let utf8_variant = Utf8Variant::Wtf8;
    let get_writable_bytes =
        move |_: DisallowGarbageCollection| Vector::<i8>::with_data(array.begin().cast(), wtf8_length as usize);
    encode_wtf8_isolate(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        0,
        MessageTemplate::WasmTrapArrayOutOfBounds,
    );
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

pub unsafe fn runtime_wasm_string_view_wtf8_encode(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_view_wtf8_encode_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_view_wtf8_encode_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(7, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0));
    let utf8_variant_value = args.positive_smi_value_at(1);
    let array =
        <DirectHandle<ByteArray>>::with_object(cast::<ByteArray, Object, _, Tagged<ByteArray>>(args.index(2)), isolate);
    let addr_double = args.number_value_at(3);
    let addr: usize = rt::f64_to_usize(addr_double);
    let start = number_to_uint32(args.index(4));
    let end = number_to_uint32(args.index(5));
    let memory = args.positive_smi_value_at(6);
    rt::dcheck!(utf8_variant_value <= Utf8Variant::LAST_UTF8_VARIANT as u32);
    rt::dcheck!(start <= end);
    // DCHECK(base::is_in_bounds<size_t>(start, end - start, array->ulength().value()));
    let utf8_variant = Utf8Variant::from_raw(utf8_variant_value as u8);
    let length = end.wrapping_sub(start) as usize;
    if !is_in_bounds_usize(addr, length, trusted_instance_data.memory_size(memory)) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    let memory_start = trusted_instance_data.memory_base(memory);
    let src = array.begin().offset(start as isize);
    let dst = memory_start.add(addr);
    rt::scoped!(vector<usize, allocator<usize>>, surrogates = vector::<usize, allocator<usize>>::new());
    if !matches!(utf8_variant, Utf8Variant::Wtf8) {
        Wtf8::scan_for_surrogates(Vector::with_data(src, length), surrogates.p());
        if matches!(utf8_variant, Utf8Variant::Utf8) && !surrogates.empty() {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapStringIsolatedSurrogate,
                initializer_list::new(),
            );
        }
    }
    mem_copy(dst.cast(), src.cast(), length);
    for surrogate in rt::values(surrogates.begin_mut().__i, surrogates.end_mut().__i) {
        rt::dcheck!(surrogate < length);
        rt::dcheck!(matches!(utf8_variant, Utf8Variant::LossyUtf8));
        Utf8::encode(dst.add(surrogate).cast(), Utf8::BAD_CHAR, 0, false);
    }
    // Unused.
    TaggedObject::from_tagged_impl(TaggedSmi::with_ptr(0).base)
}

pub unsafe fn runtime_wasm_string_view_wtf8_slice(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_view_wtf8_slice_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_view_wtf8_slice_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array =
        <DirectHandle<ByteArray>>::with_object(cast::<ByteArray, Object, _, Tagged<ByteArray>>(args.index(0)), isolate);
    let start = number_to_uint32(args.index(1));
    let end = number_to_uint32(args.index(2));
    rt::dcheck!(start < end);
    // DCHECK(base::is_in_bounds<size_t>(start, end - start, array->ulength().value()));
    // This can't throw because the result can't be too long if the input wasn't,
    // and encoding failures are ruled out too because {start}/{end} are aligned.
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_string_from_utf8_byte_array(array, start, end, Utf8Variant::Wtf8, AllocationType::Young)
            .to_handle_checked()
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_wasm_string_from_code_point(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_from_code_point_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_from_code_point_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut code_point = number_to_uint32(args.index(0));
    let shared = args.smi_value_at(1);
    // `lookup_single_character_string_from_code` might return an internalized string
    // if `code_point` is not one-byte, which is not shared.
    if (shared == 0 && code_point <= Utf16::MAX_NON_SURROGATE_CHAR_CODE)
        || (shared != 0 && code_point <= String::MAX_ONE_BYTE_CHAR_CODE as u32)
    {
        return TaggedObject::from_tagged_impl(
            isolate.factory().lookup_single_character_string_from_code(code_point as u16).deref().base.base,
        );
    }
    if code_point > 0x10FFFF {
        // Allocate a new number to preserve the to-uint conversion (e.g. if
        // args[0] == -1, we want the error message to report 4294967295).
        return throw_wasm_error(
            isolate,
            MessageTemplate::InvalidCodePoint,
            initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_from_uint_young(code_point),
            )]),
        );
    }
    if shared != 0 && code_point <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        let result = <DirectHandle<SeqTwoByteString>>::from_handle(
            isolate.factory().new_raw_shared_two_byte_string(1).to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        copy_chars_u32(result.get_chars(no_gc).raw(), code_point.p().raw(), 1);
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    let mut char_buffer: [u16; 2] = [Utf16::lead_surrogate(code_point), Utf16::trail_surrogate(code_point)];
    let result = <DirectHandle<SeqTwoByteString>>::from_handle(
        (if shared != 0 {
            isolate.factory().new_raw_shared_two_byte_string(rt::len(char_buffer.p()) as u32)
        } else {
            isolate.factory().new_raw_two_byte_string(
                rt::len(char_buffer.p()) as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
        })
        .to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    copy_chars_u16_u16(result.get_chars(no_gc).raw(), char_buffer.p().raw() as *const u16, arraysize!(char_buffer));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_wasm_string_hash(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_hash_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_hash_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let string = cast::<String, Object, _, Tagged<String>>(args.index(0));
    let hash = string.ensure_hash();
    TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base)
}

pub unsafe fn runtime_wasm_string_add_no_map_check_shared(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_add_no_map_check_shared_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_add_no_map_check_shared_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(0)), isolate);
    let right = <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(args.index(1)), isolate);
    let mut result = <DirectHandle<String>>::new();
    if isolate.factory().wasm_string_add_shared(left, right).to_handle(result.p()) {
        TaggedObject::from_tagged_impl(result.deref().base.base)
    } else {
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    }
}

/// For cont.new: this initializes the continuation with a new stack and with the
/// given function reference, such that calling "resume" on it will call the
/// function on the new stack.
pub unsafe fn runtime_wasm_allocate_continuation(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // For cont.new: this initializes the continuation with a new stack and with the
    // given function reference, such that calling "resume" on it will call the
    // function on the new stack.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_continuation_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_continuation_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.index(0)),
        isolate,
    );
    let func_ref = <DirectHandle<WasmFuncRef>>::with_object(
        cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(args.index(1)),
        isolate,
    );
    let sig_id = CanonicalTypeIndex { base: TypeIndex { index: args.smi_value_at(2) as u32 } };
    rt::scoped!(unique_ptr<StackMemory, default_delete<StackMemory>>, stack = isolate.stack_pool().get_or_allocate());
    let stack_obj = isolate.factory().new_wasm_stack_object(stack.get());
    let sig = get_type_canonicalizer().lookup_function_signature(sig_id);
    let pair { first: arg_buffer_size, second: alignment } = get_buffer_size_and_alignment_for(sig.parameters());
    stack.jmpbuf().m().fp = NULL_ADDRESS;
    let arg_buffer = round_down_usize(stack.base().wrapping_sub(arg_buffer_size as usize), alignment as isize);
    stack.set_arg_buffer(arg_buffer);
    stack.jmpbuf().m().sp = arg_buffer;
    // Return address slot. The wrapper returns by switching to the parent
    // jump buffer and does not actually use this slot, but it is read by the
    // profiler.
    let p = stack.jmpbuf().sp.p();
    *p.m() = (*p).wrapping_sub(SYSTEM_POINTER_SIZE as usize);
    *memory::<usize>(stack.jmpbuf().sp).m() = NULL_ADDRESS;
    stack.jmpbuf().m().state = StackState::Suspended;
    stack.jmpbuf().m().stack_limit = stack.jslimit();
    stack.jmpbuf().m().is_on_central_stack = false;
    stack.jmpbuf().m().parent = Ptr::null();
    stack.set_index(isolate.wasm_stacks().size());
    // TODO(thibaudm): Store the WasmCodePointer instead.
    let key = StackEntryWrapperCacheKey::new(sig);
    rt::scoped!(
        shared_ptr<WasmWrapperHandle>,
        wrapper = get_wasm_stack_entry_wrapper_cache().get_compiled(isolate, key)
    );
    stack.jmpbuf().m().pc = wrapper.code().instruction_start();
    trusted_instance_data.native_module().register_stack_entry_wrapper(shared_ptr::new_move(wrapper.p()));
    stack.set_param_types(sig.parameters());
    stack.set_signature_id(sig.index());
    let cont = isolate.factory().new_wasm_continuation_object(stack_obj);
    // Set the references after the heap allocation, so that they are not
    // immediately stale from a potential GC.
    stack.set_func_ref(func_ref.deref());
    stack.set_current_continuation(cont.deref());
    stack.set_stack_obj(stack_obj.deref());
    isolate.wasm_stacks().emplace_back_with_arg::<unique_ptr<StackMemory, default_delete<StackMemory>>, _>(stack.p());
    TaggedObject::from_tagged_impl(cont.deref().base.base)
}

pub unsafe fn runtime_wasm_type_assertion_failed(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_type_assertion_failed_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_type_assertion_failed_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    // The "FuzzerSecurityIssueHigh" is needed to label crashes of this as
    // security issues in ClusterFuzz.
    fatal!(c"[FuzzerSecurityIssueHigh] Wasm type assertion violation")
}
