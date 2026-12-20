// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-wasm.cc

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{NULL_ADDRESS, SMI_MAX_VALUE};
use crate::include::v8_maybe::{Maybe, just};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, make_shared, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetU32;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStackMemory, vector};
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::logging::{check, check_3, fatal, unreachable};
use crate::src::base::macros::{arraysize, round_down_usize};
use crate::src::base::memory::memory;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize, SharedFlag};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::vector::{ConstVector, Vector, vector_of_initializer_list};
use crate::src::builtins::data_view_ops::{DataViewOp, to_string};
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, DONT_ADAPT, LanguageMode, MAX_UINT32, RELEASE_STORE,
    SYSTEM_POINTER_SIZE, ShouldThrow, StoreOrigin,
};
use crate::src::common::message_template::{MessageTemplate, message_template_from_int};
use crate::src::common::ptr_compr::MainCage;
use crate::src::debug::debug::{Debug, DebugScope};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frames::{
    FirstStackOnly, FrameSummaries, StackFrame, StackFrameIterator, StackFrameIteratorBase, WasmFrame,
};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexManagedObjectWaitList};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, return_result_or_failure, throw_new_error_return_failure};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::logging::counters::DelayedCounterUpdates;
use crate::src::numbers::conversions::{number_to_int32, number_to_uint32};
use crate::src::objects::backing_store::{BackingStore, GrowMode};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase};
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
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{DONT_ENUM, NONE, PropertyCellType, PropertyDetails, PropertyKind};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, FlatContent, SeqTwoByteString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionMapJSReceiver, make_strong_union,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{HeapObjectReference, JSAny, MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::{EncodingResult, UnicodeConfig, Utf16, Utf8, Utf8Variant, Wtf8};
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u32, mem_copy, mem_move};
use crate::src::utils::utils::printf;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_compiler::JSToWasmWrapperCompilationUnit;
use crate::src::wasm::module_compiler::{compile_lazy, tier_up_now_for_testing, trigger_tier_up};
use crate::src::wasm::module_instantiate::{
    ImportCallKind, PrecreateExternal, ResolvedWasmImport, initialize_element_segment,
};
use crate::src::wasm::stacks::{StackMemory, StackPool, StackState, get_buffer_size_and_alignment_for};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, RefTypeKind, TypeIndex, WASM_I8,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::EXTERNAL_FUNCTION;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::{
    MAX_CONFIGURE_ALL_METHODS, MAX_CONFIGURE_ALL_STATIC_PROPERTIES, V8_MAX_WASM_STRING_LITERALS, V8_MAX_WASM_TABLE_SIZE,
};
use crate::src::wasm::wasm_module::{
    WasmModule, WireBytesRef, declared_function_index, jump_table_offset, num_feedback_slots,
};
use crate::src::wasm::wasm_objects::{
    CONSTRUCTOR_FUNCTION_CONTEXT_LENGTH, CONSTRUCTOR_FUNCTION_CONTEXT_SLOT, METHOD_WRAPPER_CONTEXT_LENGTH,
    METHOD_WRAPPER_CONTEXT_SLOT, UnshareStringsMode, WasmArray, WasmCustomMap, WasmExceptionPackage, WasmExceptionTag,
    WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmImportData, WasmInstanceObject,
    WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmScript, WasmStruct, WasmSuspenderObject,
    WasmTableObject, WasmTagObject, WasmTrustedInstanceData, WasmTypeInfo, js_to_wasm_object, wasm_to_js_object,
};
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ARRAY_WAIT, EXPR_CALL_FUNCTION, EXPR_CALL_REF, EXPR_REF_AS_NON_NULL, EXPR_RETURN_CALL,
    EXPR_RETURN_CALL_REF, GC_PREFIX, WasmOpcode,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::WellKnownImport;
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

impl RuntimeArgumentsWithoutHandles {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, skipped_frame_types: initializer_list<u32>) {
        StackFrameIterator::construct_with_thread_local_top_and_first_stack_only(
            &raw mut (*this).frame_iterator,
            isolate,
            Isolate::thread_local_top_mut(isolate),
            FirstStackOnly { _empty: 0 },
        );
        // We skip at least one frame.
        // DCHECK_LT(0, skipped_frame_types.size());
        for type_ in rt::values(skipped_frame_types.begin(), skipped_frame_types.end()) {
            // DCHECK_EQ(type, frame_iterator.frame()->type());
            StackFrameIterator::advance(&raw mut (*this).frame_iterator);
        }
        // Type check the frame where the iterator stopped now.
        // DCHECK_NOT_NULL(frame());
    }

    #[inline]
    pub unsafe fn frame(this: *mut Self) -> *mut WasmFrame {
        WasmFrame::cast(StackFrameIterator::frame(&raw const (*this).frame_iterator))
    }
}

pub unsafe fn throw_wasm_error(
    isolate: *mut Isolate,
    message: MessageTemplate,
    args: initializer_list<DirectHandle<Object>>,
) -> TaggedObject {
    let error_obj = DirectHandle::from_handle(Factory::new_wasm_runtime_error_with_args(
        Isolate::factory(isolate),
        message,
        vector_of_initializer_list(args),
    ));
    JSObject::add_property(
        isolate,
        error_obj,
        DirectHandle::from_handle_symbol(FactoryBase::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        DirectHandle::from_handle_true(FactoryBase::<Factory>::true_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        NONE,
    );
    Isolate::throw(isolate, TaggedObject::from_tagged_impl(error_obj.deref().base.base), ptr::null_mut(), false)
}

pub unsafe fn runtime_wasm_wasm_to_js_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_wasm_to_js_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_wasm_to_js_object_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let value = DirectHandle::<Object>::with_object_object(args.base.index(0), isolate);
    wasm_to_js_object(isolate, value, UnshareStringsMode::UnshareStrings).deref_object()
}

/// Identical to runtime_wasm_wasm_to_js_object, except it keeps shared strings.
pub unsafe fn runtime_wasm_extern_convert_any(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Identical to runtime_wasm_wasm_to_js_object, except it keeps shared strings.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_extern_convert_any_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_extern_convert_any_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let value = DirectHandle::<Object>::with_object_object(args.base.index(0), isolate);
    wasm_to_js_object(isolate, value, UnshareStringsMode::KeepSharedStrings).deref_object()
}

/// Parameters:
/// args[0]: the object, any JS value.
/// args[1]: the expected canonicalized ValueType, Smi-tagged.
/// Type checks the object against the type; if the check succeeds, returns the
/// object in its wasm representation; otherwise throws a type error.
pub unsafe fn runtime_wasm_js_to_wasm_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Parameters:
    // args[0]: the object, any JS value.
    // args[1]: the expected canonicalized ValueType, Smi-tagged.
    // Type checks the object against the type; if the check succeeds, returns the
    // object in its wasm representation; otherwise throws a type error.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_js_to_wasm_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_js_to_wasm_object_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let value = DirectHandle::<Object>::with_object_object(args.base.index(0), isolate);
    // Make sure ValueType fits properly in a Smi.
    let raw_type = args.base.smi_value_at(1);
    let expected = CanonicalValueType::from_raw_bit_field(raw_type as u32);
    let mut error_message = ptr::null::<i8>();
    let mut result = DirectHandle::<Object>::new();
    let success = js_to_wasm_object(isolate, value, expected, &raw mut error_message).to_handle(&raw mut result);
    let ret_: TaggedObject = if success {
        result.deref_object()
    } else {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::WasmTrapJSTypeError)
                    .deref()
                    .base
                    .base,
            ),
            ptr::null_mut(),
            false,
        )
    };
    ret_
}

pub unsafe fn runtime_wasm_memory_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_memory_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_memory_grow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    // {memory_index} and {delta_pages} are checked to be positive Smis in the
    // WasmMemoryGrow builtin which calls this runtime function.
    let memory_index = args.base.positive_smi_value_at(1);
    let delta_pages = args.base.positive_smi_value_at(2);
    let memory_object = DirectHandle::with_object(
        WasmTrustedInstanceData::memory_object(trusted_instance_data.arrow(), memory_index as i32),
        isolate,
    );
    let ret_ = WasmMemoryObject::grow(isolate, memory_object, delta_pages, GrowMode::GrowBy);
    // The WasmMemoryGrow builtin which calls this runtime function expects us to
    // always return a Smi.
    rt::dcheck!(!Isolate::has_exception(isolate) || is_termination_exception_object(Isolate::exception(isolate)));
    TaggedObject::from_tagged_impl(Smi::from_int(ret_).base)
}

/// Determines the trap message for trap handler traps by decoding the
/// instruction at the faulting bytecode position when MessageTemplate::kNone is
/// passed.
pub unsafe fn determine_trap_handler_message(isolate: *mut Isolate) -> MessageTemplate {
    rt::local!(
        frame_finder =
            FrameFinder::construct(isolate, initializer_list::of(&[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK]))
    );
    let frame = FrameFinder::frame(frame_finder);
    let pos = WasmFrame::dyn_position(frame);
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let wire_bytes = NativeModule::wire_bytes(WasmCode::native_module(WasmFrame::wasm_code(frame)));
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
        op = Decoder::read_prefixed_opcode_no_validation_tag(
            &mut rt::scoped(Decoder::new(wire_bytes, 0)).0,
            wire_bytes.begin().offset(pos as isize),
        )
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

pub unsafe fn runtime_throw_wasm_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    check!(Isolate::is_on_central_stack(isolate), c"isolate->IsOnCentralStack()");
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let mut message = message_template_from_int(args.base.smi_value_at(0));
    if matches!(message, MessageTemplate::None) {
        message = determine_trap_handler_message(isolate);
    }
    throw_wasm_error(isolate, message, initializer_list::new())
}

pub unsafe fn runtime_throw_wasm_stack_overflow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_stack_overflow_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_LE(0, args.length());
pub unsafe fn runtime_throw_wasm_stack_overflow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    Isolate::stack_overflow(isolate)
}

pub unsafe fn runtime_wasm_throw_js_type_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_js_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_js_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::WasmTrapJSTypeError));
}

pub unsafe fn runtime_throw_wasm_jspi_suspend_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_jspi_suspend_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_jspi_suspend_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let mut message = MessageTemplate::WasmSuspendJSFrames;
    let suspender = IsolateData::active_suspender(Isolate::isolate_data_mut(isolate));
    if is_undefined(WasmSuspenderObject::resume(suspender.arrow()).base) {
        // We are not within a valid "WebAssembly.promising" scope. This is either a
        // suspender created for a non-promising export call under the stress mode,
        // or the sentinel suspender representing the initial stack.
        // Throw with a more precise error message.
        message = MessageTemplate::WasmSuspendError;
    }
    let error_obj = DirectHandle::from_handle(Factory::new_wasm_suspend_error(Isolate::factory(isolate), message));
    Isolate::throw(isolate, TaggedObject::from_tagged_impl(error_obj.deref().base.base), ptr::null_mut(), false)
}

pub unsafe fn runtime_throw_wasm_fx_suspend_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_fx_suspend_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_fx_suspend_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let message = MessageTemplate::WasmFXSuspendError;
    let error_obj = DirectHandle::from_handle(Factory::new_wasm_suspend_error(Isolate::factory(isolate), message));
    Isolate::throw(isolate, TaggedObject::from_tagged_impl(error_obj.deref().base.base), ptr::null_mut(), false)
}

pub unsafe fn runtime_wasm_throw_range_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_range_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_range_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    throw_new_error_return_failure!(isolate, new_range_error(message_id));
}

pub unsafe fn runtime_wasm_throw_data_view_type_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_data_view_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_data_view_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    let op = DataViewOp::from_raw(Isolate::error_message_param(isolate));
    let op_name = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        to_string(op),
        AllocationType::Young,
    ));
    let value = DirectHandle::<Object>::with_object_object(args.base.index(1), isolate);
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_object_direct_handle_string_direct_handle(message_id, op_name, value)
    );
}

pub unsafe fn runtime_wasm_throw_data_view_detached_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_data_view_detached_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_data_view_detached_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    let op = DataViewOp::from_raw(Isolate::error_message_param(isolate));
    let op_name = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        to_string(op),
        AllocationType::Young,
    ));
    throw_new_error_return_failure!(isolate, new_type_error_with_args_string_direct_handle(message_id, op_name));
}

pub unsafe fn runtime_wasm_throw_type_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    let arg = DirectHandle::<Object>::with_object_object(args.base.index(1), isolate);
    if is_smi_object(arg.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(message_id));
    } else {
        throw_new_error_return_failure!(isolate, new_type_error_with_args_object_direct_handle(message_id, arg));
    }
}

pub unsafe fn runtime_wasm_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(2));
    let context =
        <Tagged<Context>>::from_tagged(WasmTrustedInstanceData::native_context(trusted_instance_data.arrow()));
    Isolate::set_context(isolate, context);
    let tag = DirectHandle::with_object(
        cast::<WasmExceptionTag, Object, _, Tagged<WasmExceptionTag>>(args.base.index(0)),
        isolate,
    );
    let values =
        DirectHandle::with_object(cast::<FixedArray, Object, _, Tagged<FixedArray>>(args.base.index(1)), isolate);
    let js_tag = cast::<WasmTagObject, JSObject, _, Tagged<WasmTagObject>>(Context::wasm_js_tag(context.arrow()));
    if tag.deref().base.base.eq(WasmTagObject::tag(js_tag.arrow()).base) {
        Isolate::throw(
            isolate,
            <TaggedArrayBase<FixedArray, Object>>::get(
                values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            ptr::null_mut(),
            false,
        )
    } else {
        let exception = WasmExceptionPackage::make_fixed_array(isolate, tag, values, MaybeDirectHandle::new());
        Isolate::throw(isolate, TaggedObject::from_tagged_impl(exception.deref().base.base), ptr::null_mut(), false)
    }
}

pub unsafe fn runtime_wasm_re_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_re_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_re_throw_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    Isolate::re_throw(isolate, args.base.index(0))
}

pub unsafe fn runtime_wasm_stack_guard(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_stack_guard_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_stack_guard_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let gap = args.base.positive_smi_value_at(0);
    // Check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::wasm_has_overflowed(&raw const check, gap as usize) {
        return Isolate::stack_overflow(isolate);
    }
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect)
}

/// For loop back edges in optimized code. Avoids triggering side effects that
/// could get in the way of optimizations, and doesn't need to check for real
/// stack overflows because loops don't change the stack height.
/// Note: API interrupts for debugging purposes can execute arbitrary JS,
/// and we don't guard against that here. So for very particular (and presumably
/// very unlikely) circumstances, debugging sessions can cause crashes.
/// To properly fix that, we should implement lazy-deopt support for Wasm.
pub unsafe fn runtime_wasm_stack_guard_loop(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // For loop back edges in optimized code. Avoids triggering side effects that
    // could get in the way of optimizations, and doesn't need to check for real
    // stack overflows because loops don't change the stack height.
    // Note: API interrupts for debugging purposes can execute arbitrary JS,
    // and we don't guard against that here. So for very particular (and presumably
    // very unlikely) circumstances, debugging sessions can cause crashes.
    // To properly fix that, we should implement lazy-deopt support for Wasm.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_stack_guard_loop_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_EQ(0, args.length());
pub unsafe fn runtime_wasm_stack_guard_loop_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::NoHeapWrites)
}

pub unsafe fn runtime_wasm_compile_lazy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_compile_lazy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_compile_lazy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let func_index = args.base.smi_value_at(1);
    // Note: This runtime function *must not* cause a GC, because the calling
    // builtin (also called "WasmCompileLazy") spilled all arguments to the call
    // but those are never visited by GC.
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    // A raw pointer is fine here, as the native module is kept alive by the
    // caller implicitly (via the `WasmTrustedInstanceData`).
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow());
    rt::dcheck!(Isolate::context(isolate).base.is_null());
    // DCHECK(trusted_instance_data->has_native_context());
    Isolate::set_context(
        isolate,
        Tagged::from_tagged(WasmTrustedInstanceData::native_context(trusted_instance_data.arrow())),
    );
    compile_lazy(isolate, native_module, func_index);
    DelayedCounterUpdates::publish(NativeModule::counter_updates(native_module), isolate);
    TaggedObject::from_tagged_impl(
        Smi::from_int(jump_table_offset(NativeModule::module(native_module), func_index)).base,
    )
}

pub unsafe fn allocate_feedback_vector(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    declared_func_index: i32,
) -> Tagged<FixedArray> {
    rt::dcheck!(Isolate::context(isolate).base.is_null());
    Isolate::set_context(
        isolate,
        Tagged::from_tagged(WasmTrustedInstanceData::native_context(trusted_instance_data.arrow().arrow().arrow())),
    );
    let module =
        NativeModule::module(WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()));
    let func_index = declared_func_index.wrapping_add((*module).num_imported_functions as i32);
    let num_slots = num_feedback_slots(module, func_index);
    let vector = FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        num_slots as u32,
        AllocationType::Young,
    );
    // DCHECK_EQ(trusted_instance_data->feedback_vectors()->get(declared_func_index), Smi::zero());
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        WasmTrustedInstanceData::feedback_vectors(trusted_instance_data.arrow().arrow().arrow()).arrow()
            as *mut TaggedArrayBase<FixedArray, Object>,
        declared_func_index as u32,
        TaggedObject::from_tagged_impl(vector.deref().base.base),
        DEFAULT_MODE,
    );
    Isolate::set_context(isolate, Tagged::new());
    vector.deref()
}

pub unsafe fn runtime_wasm_allocate_feedback_vector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_feedback_vector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_feedback_vector_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    // DCHECK(v8_flags.wasm_inlining);
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let declared_func_index = args.base.smi_value_at(1);
    let native_module_stack_slot = args.base.address_of_arg_at(2) as *mut *mut NativeModule;
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow());
    // We have to save the native_module on the stack, in case the allocation
    // triggers a GC and we need the module to scan LiftoffSetupFrame stack frame.
    *native_module_stack_slot = native_module;
    TaggedObject::from_tagged_impl(
        allocate_feedback_vector(isolate, trusted_instance_data, declared_func_index).base.base,
    )
}

pub unsafe fn runtime_wasm_liftoff_deopt_finish(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_liftoff_deopt_finish_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_liftoff_deopt_finish_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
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
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            let frame = StackFrameIterator::frame(it);
            if StackFrame::is_wasm(frame) && WasmCode::is_liftoff(WasmFrame::wasm_code(WasmFrame::cast(frame))) {
                let wasm_frame = WasmFrame::cast(frame);
                let trusted_instance_data =
                    DirectHandle::with_object(WasmFrame::dyn_trusted_instance_data(wasm_frame), isolate);
                let vector_address = StackFrame::fp(wasm_frame as *const StackFrame)
                    .wrapping_sub(WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET as usize);
                let feedback_slot_value = TaggedObject::with_usize(*memory::<isize>(vector_address) as usize);
                check!(feedback_slot_value.base.is_smi(), c"feedback_slot_value.IsSmi()");
                let declared_func_index = cast::<Smi, Object, _, TaggedSmi>(feedback_slot_value).value();
                let mut vector = <TaggedArrayBase<FixedArray, Object>>::get(
                    WasmTrustedInstanceData::feedback_vectors(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    declared_func_index as u32,
                );
                // If the vector doesn't exist, allocate a new feedback vector. This
                // happens if the corresponding function wasn't executed in Liftoff yet
                // for this particular module instantiation.
                if vector.base.eq(Smi::zero().base) {
                    if V8_FLAGS.trace_deopt_verbose.to_value() {
                        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
                        let module_func_index = (NativeModule::num_imported_functions(
                            WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()),
                        ) as i32)
                            .wrapping_add(declared_func_index);
                        let code = NativeModule::get_code(
                            WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()),
                            module_func_index as u32,
                        ) as *const WasmCode;
                        {
                            rt::temp!(t, string);
                            printf(
                                c"Wasm deoptimization: allocating feedback vector for function %s [%d]\n".as_ptr(),
                                rt::va!(
                                    if !code.is_null() {
                                        WasmCode::debug_name(t.p(), code);
                                        string::c_str_i8(t.live())
                                    } else {
                                        c"<no code object>".as_ptr()
                                    },
                                    module_func_index
                                ),
                            );
                        }
                    }
                    TaggedObject::assign(
                        &raw mut vector,
                        allocate_feedback_vector(isolate, trusted_instance_data, declared_func_index).base.base,
                    );
                }
                rt::memcpy_inline(
                    vector_address as *mut rt::c_void,
                    &raw mut vector as *const rt::c_void,
                    size_of::<isize>(),
                );
                i = i.wrapping_add(1);
                if i == deopt_frame_count {
                    // All deopt frames have been visited.
                    break;
                }
            }
            StackFrameIterator::advance(it);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn replace_js_to_wasm_wrapper(
    isolate: *mut Isolate,
    trusted_instance_data: Tagged<WasmTrustedInstanceData>,
    function_index: i32,
    wrapper_code: Tagged<Code>,
) {
    let mut func_ref = <Tagged<WasmFuncRef>>::new();
    // Always expect a func_ref. If this fails, we are maybe compiling a wrapper
    // for the start function. This function is only called once, so this should
    // not happen.
    check!(
        WasmTrustedInstanceData::try_get_func_ref(trusted_instance_data.arrow(), function_index, &raw mut func_ref),
        c"trusted_instance_data->try_get_func_ref(function_index, &func_ref)"
    );
    let mut external_function = <Tagged<JSFunction>>::new();
    check!(
        WasmInternalFunction::try_get_external(
            WasmFuncRef::internal(func_ref.arrow(), IsolateForSandbox::new(isolate)).arrow(),
            &raw mut external_function
        ),
        c"func_ref->internal(isolate)->try_get_external(&external_function)"
    );
    check!(
        SharedFunctionInfo::has_wasm_exported_function_data(
            JSFunction::shared(external_function.arrow()).arrow(),
            IsolateForSandbox::new(isolate)
        ),
        c"external_function->shared()->HasWasmExportedFunctionData(isolate)"
    );
    JSFunction::update_code(external_function.arrow(), isolate, wrapper_code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
}

pub unsafe fn runtime_tier_up_js_to_wasm_wrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_tier_up_js_to_wasm_wrapper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_tier_up_js_to_wasm_wrapper_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    // Avoid allocating a HandleScope and handles on the fast path.
    let mut function_data =
        sbx_cast::<WasmExportedFunctionData, _, CastTraitsWasmExportedFunctionData>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(args.base.index(0)));
    let mut trusted_data = WasmExportedFunctionData::instance_data(function_data.arrow());
    let module = WasmTrustedInstanceData::module(trusted_data.arrow());
    let function_index = WasmExportedFunctionData::function_index(function_data.arrow());
    let function = vector::index(&raw const (*module).functions, function_index as usize);
    let sig_id = WasmModule::canonical_sig_id(module, (*function).sig_index);
    let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id);
    let mut wrapper_code = WasmExportWrapperCache::get(isolate, sig_id);
    if wrapper_code.base.is_null() {
        // Set the context on the isolate and open a handle scope for allocation of
        // new objects. Wrap {trusted_data} in a handle so it survives GCs.
        rt::dcheck!(Isolate::context(isolate).base.is_null());
        Isolate::set_context(
            isolate,
            Tagged::from_tagged(WasmTrustedInstanceData::native_context(trusted_data.arrow())),
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let trusted_data_handle = DirectHandle::with_object(trusted_data, isolate);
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
    for exp in rt::values(
        vector::begin(&raw const (*module).export_table).__i,
        vector::end(&raw const (*module).export_table).__i,
    ) {
        if exp.kind != EXTERNAL_FUNCTION {
            continue;
        }
        let index = exp.index as i32;
        if index == function_index {
            // Already replaced.
            continue;
        }
        let exp_function = vector::index(&raw const (*module).functions, index as usize);
        if !WasmModule::canonical_sig_id(module, (*exp_function).sig_index).eq(sig_id) {
            // Different signature.
            continue;
        }
        replace_js_to_wasm_wrapper(isolate, trusted_data, index, wrapper_code);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_wasm_external_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_is_wasm_external_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_EQ(1, args.length());
pub unsafe fn runtime_is_wasm_external_function_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap_mut(isolate),
            WasmExternalFunction::is_wasm_external_function(args.base.index(0)),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_tier_up_wasm_to_js_wrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_tier_up_wasm_to_js_wrapper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_tier_up_wasm_to_js_wrapper_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let import_data = DirectHandle::with_object(
        sbx_cast::<WasmImportData, _, CastTraitsWasmImportData>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(args.base.index(0))),
        isolate,
    );
    rt::dcheck!(Isolate::context(isolate).base.is_null());
    Isolate::set_context(
        isolate,
        Tagged::from_tagged(WasmImportData::native_context(import_data.arrow().arrow().arrow())),
    );
    let sig = WasmImportData::sig(import_data.arrow().arrow().arrow());
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    // Compile a wrapper for the target callable.
    let mut callable = DirectHandle::with_object(
        cast::<JSReceiver, Union<JSReceiver, Undefined>, _, Tagged<JSReceiver>>(WasmImportData::callable(
            import_data.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let suspend = WasmImportData::suspend(import_data.arrow().arrow().arrow());
    // We don't need to care about exactness of the import here, because that
    // has already been validated (hence no LinkError can happen here).
    let expected_type =
        CanonicalValueType::ref_(CanonicalSig::index(sig), SharedFlag::new(false), RefTypeKind::Function);
    rt::local!(
        resolved = ResolvedWasmImport::construct(
            DirectHandle::<WasmTrustedInstanceData>::new(),
            -1,
            callable,
            expected_type,
            sig,
            WellKnownImport::Uninstantiated
        )
    );
    let kind = ResolvedWasmImport::kind(resolved);
    callable = ResolvedWasmImport::callable(resolved);
    rt::dcheck!(!matches!(kind, ImportCallKind::LinkError));
    rt::dcheck!(!matches!(kind, ImportCallKind::WasmToWasm));
    rt::dcheck!(!matches!(kind, ImportCallKind::ReexportedJSFunction));
    let mut expected_arity = Signature::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
    if matches!(kind, ImportCallKind::JSFunction) {
        expected_arity = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
            JSFunction::shared(
                cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable).arrow().arrow().arrow(),
            )
            .arrow(),
        ) as i32;
    }
    // Lookup or compile a wrapper. The returned wrapper handle is not needed
    // because get_compiled updates the code pointer table entry in-place.
    let cache = get_wasm_import_wrapper_cache();
    &mut rt::scoped(<WasmWrapperCache<ImportWrapperCacheKey>>::get_compiled(
        cache as *mut WasmWrapperCache<ImportWrapperCacheKey>,
        isolate,
        ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend),
    ))
    .0 as *mut shared_ptr<WasmWrapperHandle>;
    WasmWrapperCache::publish_counter_updates(cache as *mut WasmWrapperCache<ImportWrapperCacheKey>, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_tier_up(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_trigger_tier_up_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trigger_tier_up_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    {
        // The main code does not allocate, but interrupt handling below could.
        // DCHECK_EQ(1, args.length());
        let trusted_data =
            trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
        rt::local!(frame_finder = FrameFinder::construct(isolate, initializer_list::of(&[StackFrame::EXIT])));
        let frame = FrameFinder::frame(frame_finder);
        let mut func_index = WasmFrame::get_innermost_function_index(frame);
        // DCHECK_EQ(trusted_data, frame->trusted_instance_data());
        if V8_FLAGS.wasm_sync_tier_up.to_value()
            && !V8_FLAGS.wasm_generate_compilation_hints.to_value()
            && !V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
        {
            if !NativeModule::has_code_with_tier(
                WasmTrustedInstanceData::native_module(trusted_data.arrow()),
                func_index as u32,
                ExecutionTier::Turbofan,
            ) {
                tier_up_now_for_testing(isolate, trusted_data, func_index);
            }
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index =
                declared_function_index(WasmTrustedInstanceData::module(trusted_data.arrow()), func_index);
            __atomic_base::store(
                &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_data.arrow())
                    .offset(array_index as isize))
                .base
                .base,
                V8_FLAGS.wasm_tiering_budget.to_value() as u32,
                MEMORY_ORDER_RELAXED,
            );
        } else if V8_FLAGS.wasm_generate_compilation_hints.to_value()
            || V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
        {
            // In this case, we do not tierup functions. However we have to remember
            // that we marked them for tierup.
            let _marked_for_tierup_mutex_guard = rt::scoped(MutexGuard::new(
                &raw mut (*(WasmTrustedInstanceData::module(trusted_data.arrow()) as *mut WasmModule))
                    .compilation_hints_mutex,
            ));
            UnorderedSetU32::emplace(
                &raw mut (*(WasmTrustedInstanceData::module(trusted_data.arrow()) as *mut WasmModule))
                    .marked_for_tierup,
                &raw mut func_index,
            );
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index =
                declared_function_index(WasmTrustedInstanceData::module(trusted_data.arrow()), func_index);
            __atomic_base::store(
                &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_data.arrow())
                    .offset(array_index as isize))
                .base
                .base,
                V8_FLAGS.wasm_tiering_budget.to_value() as u32,
                MEMORY_ORDER_RELAXED,
            );
        } else {
            trigger_tier_up(isolate, trusted_data, func_index);
        }
    }
    // We're reusing this interrupt mechanism to interrupt long-running loops.
    let mut check = StackLimitCheck::new(isolate);
    // We don't need to handle stack overflows here, because the function that
    // performed this runtime call did its own stack check at its beginning.
    // However, we can't DCHECK(!check.js_has_overflowed()) here, because the
    // additional stack space used by the CEntryStub and this runtime function
    // itself might have pushed us above the limit where a stack check would
    // fail.
    if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
        // Note: This might trigger a GC, which invalidates the {args} object (see
        // https://crbug.com/v8/13036#2).
        let result = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
        if is_exception_hole_object(result) {
            return result;
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_i32_atomic_wait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_i32_atomic_wait_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_i32_atomic_wait_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let memory_index = args.base.smi_value_at(1);
    let offset_double = args.base.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = number_to_int32(args.base.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(4));
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = WasmMemoryObject::backing_store(
            WasmTrustedInstanceData::memory_object(trusted_instance_data.arrow(), memory_index).arrow()
        )
    );
    // Should have trapped if address was OOB.
    // DCHECK_LT(offset, backing_store->byte_length());
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*SharedFlag::to_ref(&BackingStore::is_shared(CppGCManagedPtr::arrow_mut(&raw mut backing_store)))
        || !Isolate::allow_atomics_wait(isolate)
    {
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::of(&[DirectHandle::<Object>::from_handle_string(
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Atomics.wait".as_ptr(),
                    AllocationType::Young,
                ),
            )]),
        );
    }
    FutexEmulation::wait_wasm32(
        isolate,
        CppGCManagedPtr::raw(&raw mut backing_store),
        offset,
        expected_value,
        BigInt::as_int64(timeout_ns.arrow(), ptr::null_mut()),
    )
}

pub unsafe fn runtime_wasm_i64_atomic_wait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_i64_atomic_wait_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_i64_atomic_wait_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let memory_index = args.base.smi_value_at(1);
    let offset_double = args.base.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(4));
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = WasmMemoryObject::backing_store(
            WasmTrustedInstanceData::memory_object(trusted_instance_data.arrow(), memory_index).arrow()
        )
    );
    // Should have trapped if address was OOB.
    // DCHECK_LT(offset, backing_store->byte_length());
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*SharedFlag::to_ref(&BackingStore::is_shared(CppGCManagedPtr::arrow_mut(&raw mut backing_store)))
        || !Isolate::allow_atomics_wait(isolate)
    {
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::of(&[DirectHandle::<Object>::from_handle_string(
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Atomics.wait".as_ptr(),
                    AllocationType::Young,
                ),
            )]),
        );
    }
    FutexEmulation::wait_wasm64(
        isolate,
        CppGCManagedPtr::raw(&raw mut backing_store),
        offset,
        BigInt::as_int64(expected_value.arrow(), ptr::null_mut()),
        BigInt::as_int64(timeout_ns.arrow(), ptr::null_mut()),
    )
}

pub trait WaitWasmManagedObject<T>: Sized {
    unsafe fn wait_wasm_managed_object(
        isolate: *mut Isolate,
        object: TaggedHeapObject,
        offset: i32,
        waitqueue: Tagged<Managed<FutexManagedObjectWaitList>>,
        expected_value: T,
        rel_timeout_ns: isize,
    ) -> TaggedObject;
}

pub unsafe fn wasm_managed_object_wait<T: Copy>(
    isolate: *mut Isolate,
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
    if !HeapLayout::in_any_shared_space(object) || !Isolate::allow_atomics_wait(isolate) {
        let op_name: *const i8 =
            if is_wasm_struct_heap_object(object) { c"struct.wait".as_ptr() } else { c"array.wait".as_ptr() };
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::of(&[DirectHandle::<Object>::from_handle_string(
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    op_name,
                    AllocationType::Young,
                ),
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
        BigInt::as_int64(timeout_ns.arrow(), ptr::null_mut()),
    )
}

pub unsafe fn runtime_wasm_managed_object_wait32(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait32_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait32_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let object = cast::<HeapObject, Object, _, TaggedHeapObject>(args.base.index(0));
    let field_offset = args.base.smi_value_at(1);
    let expected_value: i32 = rt::f64_to_i32(args.base.number_value_at(2));
    let waitqueue = cast::<HeapObject, Object, _, TaggedHeapObject>(args.base.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(4));
    wasm_managed_object_wait(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_managed_object_wait64(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait64_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait64_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let object = cast::<HeapObject, Object, _, TaggedHeapObject>(args.base.index(0));
    let field_offset = args.base.smi_value_at(1);
    let expected_value = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(2));
    let waitqueue = cast::<HeapObject, Object, _, TaggedHeapObject>(args.base.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(4));
    wasm_managed_object_wait(
        isolate,
        object,
        field_offset,
        BigInt::as_int64(expected_value.arrow(), ptr::null_mut()),
        waitqueue,
        timeout_ns,
    )
}

pub unsafe fn runtime_wasm_managed_object_wait_ref(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait_ref_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait_ref_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let object = cast::<HeapObject, Object, _, TaggedHeapObject>(args.base.index(0));
    let field_offset = args.base.smi_value_at(1);
    let expected_value = args.base.index(2);
    let waitqueue = cast::<HeapObject, Object, _, TaggedHeapObject>(args.base.index(3));
    let timeout_ns = cast::<BigInt, Object, _, Tagged<BigInt>>(args.base.index(4));
    wasm_managed_object_wait(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_waitqueue_new(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_waitqueue_new_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_waitqueue_new_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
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
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> TaggedObject {
    // Handle out-of-bounds access here in the runtime call, rather
    // than having the lower-level layers deal with JS exceptions.
    if Isolate::context(isolate).base.is_null() {
        Isolate::set_context(
            isolate,
            Tagged::from_tagged(WasmTrustedInstanceData::native_context(trusted_instance_data.arrow().arrow().arrow())),
        );
    }
    throw_wasm_error(isolate, MessageTemplate::WasmTrapTableOutOfBounds, initializer_list::new())
}

pub unsafe fn runtime_wasm_ref_func(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_ref_func_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_ref_func_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let function_index = args.base.positive_smi_value_at(1);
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_internal_function_create_external_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_internal_function_create_external_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    // TODO(14564): Pass WasmFuncRef here instead of WasmInternalFunction.
    let internal = DirectHandle::with_object(
        trusted_cast::<WasmInternalFunction, Object, _, Tagged<WasmInternalFunction>>(args.base.index(0)),
        isolate,
    );
    TaggedObject::from_tagged_impl(WasmInternalFunction::get_or_create_external(internal).deref().base.base)
}

pub unsafe fn runtime_wasm_function_table_get(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_function_table_get_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_function_table_get_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let table_index = args.base.positive_smi_value_at(1);
    let entry_index = args.base.positive_smi_value_at(2);
    // DCHECK_LT(table_index, trusted_instance_data->tables()->ulength().value());
    let table = direct_handle_tagged::<WasmTableObject, Tagged<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(<TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::tables(trusted_instance_data.arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            table_index,
        )),
        isolate,
    );
    // We only use the runtime call for lazily initialized function references.
    // DCHECK(trusted_instance_data->dispatch_table(table_index) !=
    //     *isolate->factory()->empty_wasm_dispatch_table());
    if !WasmTableObject::is_in_bounds(table.arrow().arrow().arrow(), entry_index) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapTableOutOfBounds, initializer_list::new());
    }
    WasmTableObject::get(isolate, table, entry_index).deref_object()
}

pub unsafe fn runtime_wasm_function_table_set(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_function_table_set_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_function_table_set_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let table_index = args.base.positive_smi_value_at(1);
    let entry_index = args.base.positive_smi_value_at(2);
    let element = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
    // DCHECK_LT(table_index, trusted_instance_data->tables()->ulength().value());
    let table = direct_handle_tagged::<WasmTableObject, Tagged<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(<TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::tables(trusted_instance_data.arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            table_index,
        )),
        isolate,
    );
    // We only use the runtime call for lazily initialized function references.
    // DCHECK(trusted_instance_data->dispatch_table(table_index) !=
    //     *isolate->factory()->empty_wasm_dispatch_table());
    if !WasmTableObject::is_in_bounds(table.arrow().arrow().arrow(), entry_index) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapTableOutOfBounds, initializer_list::new());
    }
    let dispatch_table = DirectHandle::with_object(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.arrow(), table_index),
        isolate,
    );
    WasmTableObject::set(isolate, table, dispatch_table, entry_index, element);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_init(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_init_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_init_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let table_index = args.base.positive_smi_value_at(1);
    let elem_segment_index = args.base.positive_smi_value_at(2);
    const {
        assert!(
            V8_MAX_WASM_TABLE_SIZE < SMI_MAX_VALUE as usize,
            "Make sure clamping to Smi range doesn't make an invalid call valid"
        )
    };
    let dst = args.base.positive_smi_value_at(3);
    let src = args.base.positive_smi_value_at(4);
    let count = args.base.positive_smi_value_at(5);
    rt::dcheck!(!Isolate::context(isolate).base.is_null());
    let mut opt_error = WasmTrustedInstanceData::init_table_entries(
        isolate,
        trusted_instance_data,
        table_index,
        elem_segment_index,
        dst,
        src,
        count,
    );
    if opt_error.base.base.base.base.base.has_value() {
        return throw_wasm_error(isolate, *optional::value_mut(&raw mut opt_error), initializer_list::new());
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_copy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_copy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_copy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let table_dst_index = args.base.positive_smi_value_at(1);
    let table_src_index = args.base.positive_smi_value_at(2);
    const {
        assert!(
            V8_MAX_WASM_TABLE_SIZE < SMI_MAX_VALUE as usize,
            "Make sure clamping to Smi range doesn't make an invalid call valid"
        )
    };
    let dst = args.base.positive_smi_value_at(3);
    let src = args.base.positive_smi_value_at(4);
    let count = args.base.positive_smi_value_at(5);
    rt::dcheck!(!Isolate::context(isolate).base.is_null());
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

pub unsafe fn runtime_wasm_table_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_grow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let table_index = args.base.positive_smi_value_at(1);
    let value = DirectHandle::<Object>::with_object_object(args.base.index(2), isolate);
    let delta = args.base.positive_smi_value_at(3);
    let table = DirectHandle::with_object(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(<TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::tables(trusted_instance_data.arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            table_index,
        )),
        isolate,
    );
    let dispatch_table = DirectHandle::with_object(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.arrow(), table_index),
        isolate,
    );
    let result = WasmTableObject::grow(isolate, table, dispatch_table, delta, value);
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

pub unsafe fn runtime_wasm_table_fill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_fill_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_fill_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let table_index = args.base.positive_smi_value_at(1);
    let start = args.base.positive_smi_value_at(2);
    let value = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
    let count = args.base.positive_smi_value_at(4);
    let table = DirectHandle::with_object(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(<TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::tables(trusted_instance_data.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            table_index,
        )),
        isolate,
    );
    let table_size = WasmTableObject::current_length(table.arrow().arrow().arrow()) as u32;
    if start > table_size {
        return throw_table_out_of_bounds(isolate, trusted_instance_data);
    }
    // Even when table.fill goes out-of-bounds, as many entries as possible are
    // put into the table. Only afterwards we trap.
    let fill_count = count.min(table_size.wrapping_sub(start));
    if fill_count < count {
        return throw_table_out_of_bounds(isolate, trusted_instance_data);
    }
    let dispatch_table = DirectHandle::with_object(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.arrow().arrow().arrow(), table_index),
        isolate,
    );
    WasmTableObject::fill(isolate, table, dispatch_table, start, value, fill_count);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Returns true if any breakpoint was hit, false otherwise.
pub unsafe fn execute_wasm_debug_breaks(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    frame: *mut WasmFrame,
) -> bool {
    let script = DirectHandle::with_object(
        WasmModuleObject::script(
            WasmTrustedInstanceData::module_object(trusted_instance_data.arrow().arrow().arrow()).arrow(),
        ),
        isolate,
    );
    let debug_info = NativeModule::get_debug_info(WasmTrustedInstanceData::native_module(
        trusted_instance_data.arrow().arrow().arrow(),
    ));
    // Enter the debugger.
    rt::object!(debug_scope = DebugScope::construct(Isolate::debug(isolate)));
    // Check for instrumentation breakpoints first, but still execute regular
    // breakpoints afterwards.
    let mut paused_on_instrumentation = false;
    // DCHECK_EQ(script->break_on_entry(), !!trusted_instance_data->break_on_entry());
    if Script::break_on_entry(script.arrow().arrow().arrow()) {
        let maybe_on_entry_breakpoints = WasmScript::check_break_points(
            isolate,
            script,
            WasmScript::ON_ENTRY_BREAKPOINT_POSITION,
            StackFrame::id(frame as *const StackFrame),
        );
        Script::set_break_on_entry(script.arrow().arrow().arrow(), false);
        // Update the "break_on_entry" flag on all live instances.
        let weak_instance_list = Script::wasm_weak_instance_list(script.arrow().arrow().arrow());
        let weak_instance_len = *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(weak_instance_list.arrow()));
        for i in 0..weak_instance_len {
            if WeakArrayList::get(weak_instance_list.arrow(), i).base.is_cleared_weak() {
                continue;
            }
            WasmTrustedInstanceData::set_break_on_entry(
                WasmInstanceObject::trusted_data(
                    cast::<WasmInstanceObject, HeapObject, _, Tagged<WasmInstanceObject>>(
                        WeakArrayList::get(weak_instance_list.arrow(), i).base.get_heap_object_weak(),
                    )
                    .arrow(),
                    IsolateForSandbox::new(isolate),
                )
                .arrow(),
                false as u8,
            );
        }
        // DCHECK(!trusted_instance_data->break_on_entry());
        if !maybe_on_entry_breakpoints.is_null() {
            Debug::on_instrumentation_break(Isolate::debug(isolate));
            if Debug::has_scheduled_restart_frame(Isolate::debug(isolate)) {
                return true;
            }
            paused_on_instrumentation = true;
        }
    }
    // Check whether we hit a breakpoint.
    let mut breakpoints = DirectHandle::<FixedArray>::new();
    if Debug::break_points_active(Isolate::debug(isolate))
        && WasmScript::check_break_points(
            isolate,
            script,
            WasmFrame::dyn_position(frame),
            StackFrame::id(frame as *const StackFrame),
        )
        .to_handle(&raw mut breakpoints)
    {
        DebugInfo::clear_stepping(debug_info, isolate);
        let step_action = Debug::last_step_action(Isolate::debug(isolate));
        let break_reasons = Debug::scheduled_break_on_next_function_call(Isolate::debug(isolate));
        Debug::clear_stepping(Isolate::debug(isolate));
        // We hit one or several breakpoints. Notify the debug listeners.
        Debug::on_debug_break(Isolate::debug(isolate), breakpoints, step_action, break_reasons);
        return true;
    }
    if DebugInfo::is_stepping(debug_info, frame) && !DebugInfo::is_frame_blackboxed(debug_info, frame) {
        DebugInfo::clear_stepping(debug_info, isolate);
        let step_action = Debug::last_step_action(Isolate::debug(isolate));
        let break_reasons = Debug::scheduled_break_on_next_function_call(Isolate::debug(isolate));
        Debug::clear_stepping(Isolate::debug(isolate));
        if Debug::continue_stepping_if_skipped(Isolate::debug(isolate), step_action) {
            return true;
        }
        Debug::on_debug_break(
            Isolate::debug(isolate),
            DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            step_action,
            break_reasons,
        );
        return true;
    }
    paused_on_instrumentation
}

pub unsafe fn runtime_wasm_debug_break(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_debug_break_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_debug_break_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    rt::local!(
        frame_finder =
            FrameFinder::construct(isolate, initializer_list::of(&[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK]))
    );
    let frame = FrameFinder::frame(frame_finder);
    let trusted_data = DirectHandle::with_object(WasmFrame::dyn_trusted_instance_data(frame), isolate);
    Isolate::set_context(
        isolate,
        Tagged::from_tagged(WasmTrustedInstanceData::native_context(trusted_data.arrow().arrow().arrow())),
    );
    if !execute_wasm_debug_breaks(isolate, trusted_data, frame) {
        // We did not hit a breakpoint. If we are in stepping code, but the user did
        // not request stepping, clear this (to save further calls into this runtime
        // function).
        let debug_info =
            NativeModule::get_debug_info(WasmTrustedInstanceData::native_module(trusted_data.arrow().arrow().arrow()));
        DebugInfo::clear_stepping_wasm_frame(debug_info, frame);
    }
    if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
        return Isolate::terminate_execution(isolate);
    }
    // Execute a stack check before leaving this function. This is to handle any
    // interrupts set by the debugger (e.g. termination), but also to execute Wasm
    // code GC to get rid of temporarily created Wasm code.
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
        let interrupt_object = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
        // Interrupt handling can create an exception, including the
        // termination exception.
        if is_exception_hole_object(interrupt_object) {
            return interrupt_object;
        }
        rt::dcheck!(is_undefined_object(interrupt_object));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn wasm_array_copy_impl(
    isolate: *mut Isolate,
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
    let element_type = WasmTypeInfo::element_type(
        Map::wasm_type_info(HeapObject::map(src_array.arrow() as *const HeapObject).arrow()).arrow(),
    );
    if element_type.base.is_ref() {
        let dst_slot = WasmArray::element_slot(dst_array.arrow(), dst_index);
        let src_slot = WasmArray::element_slot(src_array.arrow(), src_index);
        if overlapping_ranges {
            Heap::move_range_compressed_object_slot(
                Isolate::heap_mut(isolate),
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Heap::copy_range_compressed_object_slot(
                Isolate::heap_mut(isolate),
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    } else {
        let dst = WasmArray::element_address(dst_array.arrow(), dst_index) as *mut rt::c_void;
        let src = WasmArray::element_address(src_array.arrow(), src_index) as *mut rt::c_void;
        let copy_size = length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize;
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
pub unsafe fn runtime_wasm_array_copy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Assumes copy ranges are in-bounds and copy length > 0.
    // TODO(manoskouk): Unify part of this with the implementation in
    // wasm-extern-refs.cc
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_copy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_copy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let dst_array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(0));
    let dst_index = args.base.positive_smi_value_at(1);
    let src_array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(2));
    let src_index = args.base.positive_smi_value_at(3);
    let length = args.base.positive_smi_value_at(4);
    wasm_array_copy_impl(isolate, dst_array, dst_index, src_array, src_index, length)
}

pub unsafe fn runtime_wasm_allocate_descriptor_struct(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_descriptor_struct_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_descriptor_struct_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let trusted_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let map = DirectHandle::with_object(cast::<Map, Object, _, Tagged<Map>>(args.base.index(1)), isolate);
    let type_index = ModuleTypeIndex { base: TypeIndex { index: args.base.positive_smi_value_at(2) } };
    let first_field = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_new_segment_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_new_segment_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let is_numeric = args.base.positive_smi_value_at(1) == 0;
    let segment_index = args.base.positive_smi_value_at(2);
    let offset = args.base.positive_smi_value_at(3);
    let length = args.base.positive_smi_value_at(4);
    let rtt = DirectHandle::with_object(cast::<Map, Object, _, Tagged<Map>>(args.base.index(5)), isolate);
    let type_info = Map::wasm_type_info(rtt.arrow().arrow().arrow());
    let element_type = WasmTypeInfo::element_type(type_info.arrow());
    let allocation: AllocationType = if *SharedFlag::to_ref(&WasmTypeInfo::type_(type_info.arrow()).base.is_shared()) {
        AllocationType::SharedOld
    } else {
        AllocationType::Young
    };
    let element_size = element_type.base.value_kind_size() as u32;
    // This check also implies no overflow.
    if length > WasmArray::max_length_u32(element_size) as u32 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayTooLarge, initializer_list::new());
    }
    if is_numeric {
        rt::dcheck!(element_type.base.is_numeric());
        // No chance of overflow due to the check a few lines above.
        let length_in_bytes = length.wrapping_mul(element_size);
        let segment_source = PodArrayBase::get(
            WasmTrustedInstanceData::data_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
            segment_index,
        );
        if !is_in_bounds_u32(offset, length_in_bytes, segment_source.length()) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
        }
        let source = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
            trusted_instance_data.arrow().arrow().arrow(),
        ))
        .add(segment_source.offset() as usize)
        .add(offset as usize);
        TaggedObject::from_tagged_impl(
            Factory::new_wasm_array_from_memory(
                Isolate::factory(isolate),
                length,
                rtt,
                allocation,
                element_type,
                source,
            )
            .deref()
            .base
            .base,
        )
    } else {
        rt::dcheck!(element_type.base.is_ref());
        let elem_segment_raw = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            ),
            isolate,
        );
        let module_elem_segment = vector::index(
            &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow())).elem_segments,
            segment_index as usize,
        );
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if is_fixed_array(elem_segment_raw.deref_object()) {
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(elem_segment_raw).arrow().arrow().arrow()
                    as *const FixedArrayBase,
            ))
        } else {
            (*module_elem_segment).element_count
        };
        if !is_in_bounds_usize(offset as usize, length as usize, segment_length as usize) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapElementSegmentOutOfBounds,
                initializer_list::new(),
            );
        }
        let result = Factory::new_wasm_array_from_element_segment(
            Isolate::factory(isolate),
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

pub unsafe fn wasm_array_init_segment_impl(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    is_numeric: bool,
    segment_index: u32,
    array: DirectHandle<WasmArray>,
    array_index: u32,
    segment_offset: u32,
    length: u32,
) -> TaggedObject {
    let element_type = WasmTypeInfo::element_type(
        Map::wasm_type_info(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()).arrow(),
    );
    if is_numeric {
        rt::dcheck!(element_type.base.is_numeric());
        if !is_in_bounds_u32(array_index, length, WasmArray::length(array.arrow().arrow().arrow())) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
        }
        // No chance of overflow, due to the check above and the limit in array
        // length.
        let length_in_bytes = length.wrapping_mul(element_type.base.value_kind_size() as u32);
        let segment_source = PodArrayBase::get(
            WasmTrustedInstanceData::data_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
            segment_index,
        );
        if !is_in_bounds_u32(segment_offset, length_in_bytes, segment_source.length()) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
        }
        let wire_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
            trusted_instance_data.arrow().arrow().arrow(),
        ));
        let source = wire_bytes.begin().offset(segment_source.offset() as isize).offset(segment_offset as isize);
        let dest = WasmArray::element_address(array.arrow().arrow().arrow(), array_index) as *mut rt::c_void;
        mem_copy(dest, source as *const rt::c_void, length_in_bytes as usize);
        TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base
                .base,
        )
    } else {
        rt::dcheck!(element_type.base.is_ref());
        let elem_segment_raw = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            ),
            isolate,
        );
        let module_elem_segment = vector::index(
            &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow())).elem_segments,
            segment_index as usize,
        );
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if is_fixed_array(elem_segment_raw.deref_object()) {
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(elem_segment_raw).arrow().arrow().arrow()
                    as *const FixedArrayBase,
            ))
        } else {
            (*module_elem_segment).element_count
        };
        if !is_in_bounds_usize(segment_offset as usize, length as usize, segment_length as usize) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapElementSegmentOutOfBounds,
                initializer_list::new(),
            );
        }
        if !is_in_bounds_u32(array_index, length, WasmArray::length(array.arrow().arrow().arrow())) {
            return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
        }
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let mut opt_error = initialize_element_segment(
            isolate,
            trusted_instance_data,
            segment_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        if opt_error.base.base.base.base.base.has_value() {
            return throw_wasm_error(isolate, *optional::value_mut(&raw mut opt_error), initializer_list::new());
        }
        let elements = direct_handle_tagged::<FixedArray, Tagged<FixedArray>>(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            )),
            isolate,
        );
        if length > 0 {
            Heap::copy_range_compressed_object_slot(
                Isolate::heap_mut(isolate),
                array.deref().base,
                WasmArray::element_slot(array.arrow().arrow().arrow(), array_index),
                TaggedArrayBase::raw_field_of_element_at::<_, MainCage>(
                    elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    segment_offset,
                ),
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base
                .base,
        )
    }
}

pub unsafe fn runtime_wasm_array_init_segment(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_init_segment_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_init_segment_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(7, args.length());
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let is_numeric = args.base.positive_smi_value_at(1) == 0;
    let segment_index = args.base.positive_smi_value_at(2);
    let array = DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(3)), isolate);
    let array_index = args.base.positive_smi_value_at(4);
    let segment_offset = args.base.positive_smi_value_at(5);
    let length = args.base.positive_smi_value_at(6);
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Allocate a new suspender, and prepare for stack switching by updating the
    // active continuation, active suspender and stack limit.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_suspender_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_suspender_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let suspender = Factory::new_wasm_suspender_object_initialized(Isolate::factory(isolate));
    // Update the stack state.
    rt::scoped!(unique_ptr<StackMemory, default_delete<StackMemory>>, target_stack = StackPool::get_or_allocate(Isolate::stack_pool(isolate)));
    (*StackMemory::jmpbuf(target_stack.arrow())).parent = ptr::null_mut();
    (*StackMemory::jmpbuf(target_stack.arrow())).stack_limit = StackMemory::jslimit(target_stack.arrow());
    (*StackMemory::jmpbuf(target_stack.arrow())).sp = StackMemory::base(target_stack.arrow());
    (*StackMemory::jmpbuf(target_stack.arrow())).fp = NULL_ADDRESS;
    (*StackMemory::jmpbuf(target_stack.arrow())).state = StackState::Suspended;
    (*StackMemory::jmpbuf(target_stack.arrow())).is_on_central_stack = false;
    if V8_FLAGS.wasm_wasmfx.to_value() {
        // For now JSPI does not use the WasmStackObject, and it is only set here
        // because it is expected by WasmFX.
        StackMemory::set_stack_obj(
            target_stack.arrow(),
            Factory::new_wasm_stack_object(Isolate::factory(isolate), target_stack.get()).deref(),
        );
    }
    // Update the suspender state.
    let active_suspender = IsolateData::active_suspender(Isolate::isolate_data_mut(isolate));
    // The active suspender is about to become inactive. Record the currently
    // active stack for when we return to this suspender.
    // DCHECK_NULL(active_suspender->stack());
    WasmSuspenderObject::set_stack(
        active_suspender.arrow(),
        IsolateData::active_stack(Isolate::isolate_data_mut(isolate)),
    );
    WasmSuspenderObject::set_parent(
        suspender.arrow().arrow().arrow(),
        active_suspender,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    WasmSuspenderObject::set_stack(suspender.arrow().arrow().arrow(), target_stack.get());
    // The active stack is updated in {Isolate::switch_stacks}.
    IsolateData::set_active_suspender(Isolate::isolate_data_mut(isolate), suspender.deref());
    StackMemory::set_index(target_stack.arrow(), VectorStackMemory::size(Isolate::wasm_stacks(isolate)));
    VectorStackMemory::emplace_back_with_arg(Isolate::wasm_stacks(isolate), &raw mut target_stack);
    // Stack limit will be updated in WasmReturnPromiseOnSuspendAsm builtin.
    TaggedObject::from_tagged_impl(suspender.deref().base.base)
}

pub unsafe fn get_wasm_frame_count(isolate: *mut Isolate, suspender: Tagged<WasmSuspenderObject>) -> i32 {
    let mut count: i32 = 0;
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            let frame = StackFrameIterator::frame(it);
            if StackFrame::is_wasm(frame) {
                let wasm_frame = WasmFrame::cast(frame);
                {
                    rt::temp!(t, FrameSummaries);
                    count = count.wrapping_add(FrameSummaries::size({
                        WasmFrame::summarize(t.p(), wasm_frame, AllowAllocation::new(true));
                        t.live()
                    }));
                }
            // DCHECK(suspender_contains_frame);
            } else if StackFrame::is_javascript(frame) {
                // By construction, the first JS frame must be the JSPI entry point and is
                // outside of the captured stack. Stop the count.
                // DCHECK(!suspender_contains_frame);
                break;
            }
            StackFrameIterator::advance(it);
        }
    }
    count
}

pub unsafe fn runtime_wasm_suspended(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_suspended_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_suspended_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let awaited_promise =
        DirectHandle::with_object(cast::<JSPromise, Object, _, Tagged<JSPromise>>(args.base.index(0)), isolate);
    let suspender = DirectHandle::with_object(
        trusted_cast::<WasmSuspenderObject, Object, _, Tagged<WasmSuspenderObject>>(args.base.index(1)),
        isolate,
    );
    let throwaway = DirectHandle::from_handle(Factory::new_js_promise_without_hook(Isolate::factory(isolate)));
    let skip_frame_count = get_wasm_frame_count(isolate, suspender.deref());
    Isolate::on_async_function_suspended(isolate, throwaway, awaited_promise, skip_frame_count);
    JSPromise::set_has_handler(throwaway.arrow().arrow().arrow(), true);
    if Debug::is_active(Isolate::debug(isolate)) {
        let promise_obj =
            TaggedObject::from_tagged_impl(WasmSuspenderObject::promise(suspender.arrow().arrow().arrow()).base.base);
        if is_js_promise(promise_obj) {
            let outer_promise =
                DirectHandle::with_object(cast::<JSPromise, Object, _, Tagged<JSPromise>>(promise_obj), isolate);
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_promise(throwaway),
                DirectHandle::from_handle_symbol(FactoryBase::promise_handled_by_symbol::<Isolate>(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase<Factory>)),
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Helper function needed for the stress stack switching mode.
    // This is a runtime function to avoid writing trusted space memory from
    // generated code.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_clear_wasm_suspender_resume_field_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_wasm_suspender_resume_field_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Should only be used in stress stack switching mode.
    check_3!(V8_FLAGS.stress_wasm_stack_switching, c"v8_flags.stress_wasm_stack_switching");
    // DCHECK_EQ(1, args.length());
    let suspender = trusted_cast::<WasmSuspenderObject, Object, _, Tagged<WasmSuspenderObject>>(args.base.index(0));
    WasmSuspenderObject::set_resume(
        suspender.arrow(),
        TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup {
    pub base: Decoder,
    pub isolate: *mut Isolate,
    pub method_wrapper: DirectHandle<SharedFunctionInfo>,
}

impl PrototypesSetup {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Decoder::destroy(this as *mut Decoder); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupMethod {
    pub kind: PrototypesSetupMethodKind,
    pub is_static: bool,
    pub name: ConstVector<u8>,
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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, data: ConstVector<u8>) {
        *(this as *mut Decoder) = Decoder::new(data, 0);
        (*this).base.vptr = rt::table!(PROTOTYPES_SETUP_VTABLE);
        (*this).isolate = isolate;
        (*this).method_wrapper = DirectHandle::new();
        // kLength == 0 may look weird, but it's what you'd get for
        // function wrapper(...args) { return wasm_func(this, ...args); }.
        (*this).method_wrapper = DirectHandle::from_handle(Factory::new_shared_function_info_for_builtin(
            Isolate::factory((*this).isolate),
            MaybeDirectHandle::new(),
            builtin::WasmMethodWrapper,
            PROTOTYPES_SETUP_LENGTH,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        SharedFunctionInfo::set_native((*this).method_wrapper.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_language_mode((*this).method_wrapper.arrow().arrow().arrow(), LanguageMode::Strict);
    }
}

/// kLength == 0 may look weird, but it's what you'd get for
/// function wrapper(...args) { return wasm_func(this, ...args); }.
pub const PROTOTYPES_SETUP_LENGTH: i32 = 0;

impl PrototypesSetup {
    #[inline]
    pub unsafe fn read_utf8_string(this: *mut Self, bytes: ConstVector<u8>) -> MaybeDirectHandle<String> {
        let mut result = DirectHandle::<String>::new();
        if !Factory::new_string_from_utf8_u8(
            Isolate::factory(Self::isolate(this)),
            bytes,
            Utf8Variant::Utf8,
            AllocationType::Young,
        )
        .to_handle_direct_handle(&raw mut result)
        {
            rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(Factory::internalize_string_direct_handle_string(
            Isolate::factory(Self::isolate(this)),
            result,
        ))
    }

    #[inline]
    pub unsafe fn setup_prototypes(this: *mut Self, constructors: DirectHandle<Object>) -> TaggedObject {
        let num_prototypes = Decoder::consume_u32v(this as *mut Decoder, c"number of prototypes".as_ptr());
        let for_with_handle_isolate = Self::isolate(this);
        let mut proto_index: u32 = 0;
        let mut should_exit = !(proto_index < num_prototypes && Decoder::ok(this as *const Decoder));
        let mut for_with_handle_limit = proto_index.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
                while proto_index < num_prototypes
                    && Decoder::ok(this as *const Decoder)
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
                    let mut prototype = DirectHandle::<JSReceiver>::new();
                    if !Self::next_prototype(this, &raw mut prototype_is_null).to(&raw mut prototype)
                        && !prototype_is_null
                    {
                        rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                        );
                    }
                    let has_constructor = Decoder::consume_u32v(this as *mut Decoder, c"constructor".as_ptr());
                    if !Decoder::ok(this as *const Decoder) {
                        break;
                    }
                    if has_constructor == 1 {
                        if prototype_is_null {
                            Isolate::throw(
                                Self::isolate(this),
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_2_args_internalized_string_null(
                                        Isolate::factory(Self::isolate(this)),
                                        MessageTemplate::NonObjectPropertyStoreWithProperty,
                                        FactoryBase::<Factory>::null_value(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                                        ),
                                        FactoryBase::<Factory>::constructor_string(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                        ),
                                    )
                                    .deref()
                                    .base
                                    .base,
                                ),
                                ptr::null_mut(),
                                false,
                            );
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        let mut constructor = DirectHandle::<JSFunction>::new();
                        if !Self::next_function(this).to(&raw mut constructor) {
                            rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        let name_length =
                            Decoder::consume_u32v(this as *mut Decoder, c"constructor name length".as_ptr());
                        if !Decoder::ok(this as *const Decoder) {
                            break;
                        }
                        let name_start = Decoder::pc(this as *const Decoder);
                        Decoder::consume_bytes(this as *mut Decoder, name_length, c"skip".as_ptr());
                        if !Decoder::ok(this as *const Decoder) {
                            break;
                        }
                        let wrapped_constructor = Self::install_constructor(
                            this,
                            prototype,
                            constructor,
                            ConstVector::with_data(name_start, name_length as usize),
                            constructors,
                        );
                        if wrapped_constructor.is_null() {
                            rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        let num_statics = Decoder::consume_u32v(this as *mut Decoder, c"number of statics".as_ptr());
                        if !Decoder::ok(this as *const Decoder) {
                            break;
                        }
                        if num_statics != 0 {
                            if num_statics as usize > MAX_CONFIGURE_ALL_STATIC_PROPERTIES {
                                Isolate::throw(
                                    Self::isolate(this),
                                    TaggedObject::from_tagged_impl(
                                        Factory::new_range_error_with_args_string_handle(
                                            Isolate::factory(Self::isolate(this)),
                                            MessageTemplate::OutOfMemory,
                                            FactoryBase::new_string_from_ascii_checked(
                                                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                                c"too many constructor properties in configureAll".as_ptr(),
                                                AllocationType::Young,
                                            ),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                    ),
                                    ptr::null_mut(),
                                    false,
                                );
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                );
                            }
                            Self::to_dictionary_mode(
                                this,
                                DirectHandle::from_direct_handle_js_function(wrapped_constructor),
                                num_statics as i32,
                            );
                            for _ in 0..num_statics {
                                let method = Self::next_method(this, true);
                                if !Decoder::ok(this as *const Decoder) {
                                    break;
                                }
                                let mut function = DirectHandle::<JSFunction>::new();
                                if !Self::next_function(this).to(&raw mut function)
                                    || !Self::install_method(
                                        this,
                                        DirectHandle::from_direct_handle_js_function(wrapped_constructor),
                                        method,
                                        function,
                                    )
                                {
                                    rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                            }
                            if !Decoder::ok(this as *const Decoder) {
                                break;
                            }
                        }
                    } else if has_constructor > 1 {
                        // Contrary to other uses of the Decoder, the built-in offset reporting
                        // is not usable here, so we have to hand-roll it.
                        Decoder::errorf_u32_with_2_args_2(
                            this as *mut Decoder,
                            0,
                            c"invalid constructor count %d at data+%u".as_ptr(),
                            has_constructor,
                            Decoder::pc_offset(this as *const Decoder).wrapping_sub(1),
                        );
                        break;
                    }
                    let num_methods = Decoder::consume_u32v(this as *mut Decoder, c"number of methods".as_ptr());
                    if !Decoder::ok(this as *const Decoder) {
                        break;
                    }
                    if num_methods as usize > MAX_CONFIGURE_ALL_METHODS {
                        Isolate::throw(
                            Self::isolate(this),
                            TaggedObject::from_tagged_impl(
                                Factory::new_range_error_with_args_string_handle(
                                    Isolate::factory(Self::isolate(this)),
                                    MessageTemplate::OutOfMemory,
                                    FactoryBase::new_string_from_ascii_checked(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                        c"too many methods in configureAll".as_ptr(),
                                        AllocationType::Young,
                                    ),
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            ptr::null_mut(),
                            false,
                        );
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                        );
                    }
                    // Important: installing {constructor} on {constructors} can invoke
                    // user code. Only determine fast path eligibility and invalidate
                    // prototype chains after that.
                    let mut fast_path = false;
                    let mut dictionary = DirectHandle::<NameDictionary>::new();
                    if !prototype_is_null {
                        // DCHECK_IMPLIES(is_js_object(*prototype), Cast<JSObject>(prototype)->map()->is_prototype_map());
                        if num_methods > 0 && is_js_object_heap_object(prototype.deref().base) {
                            let proto = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(prototype);
                            Self::to_dictionary_mode(this, proto, num_methods as i32);
                            let map = HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject);
                            if Map::instance_type(map.arrow()) == instance_types::JS_OBJECT_TYPE {
                                // JS_OBJECT_TYPE implies no access checks or interceptors.
                                // DCHECK(!map->is_access_check_needed());
                                // DCHECK(!map->has_indexed_interceptor());
                                // DCHECK(!map->has_named_interceptor());
                                // DCHECK(!is_js_global_object(*proto));
                                // DCHECK(map->is_dictionary_map());
                                dictionary = direct_handle_tagged::<NameDictionary, Tagged<NameDictionary>>(
                                    JSReceiver::property_dictionary(proto.arrow().arrow().arrow() as *const JSReceiver),
                                    (*this).isolate,
                                );
                                if Map::is_extensible(map.arrow())
                                    && HashTableBase::number_of_elements(
                                        dictionary.arrow().arrow().arrow() as *const HashTableBase
                                    ) == 0
                                {
                                    // Prepare the fast path by invalidating any ICs that might
                                    // already rely on this prototype.
                                    JSObject::invalidate_prototype_chains(map);
                                    fast_path = true;
                                }
                            }
                        }
                    } else if num_methods > 0 {
                        rt::dcheck!(prototype_is_null);
                        Isolate::throw(
                            Self::isolate(this),
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error_with_2_args_internalized_string_null(
                                    Isolate::factory(Self::isolate(this)),
                                    MessageTemplate::NonObjectPropertyStoreWithProperty,
                                    FactoryBase::<Factory>::null_value(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                                    ),
                                    FactoryBase::<Factory>::constructor_string(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                                    ),
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            ptr::null_mut(),
                            false,
                        );
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                        );
                    }
                    let mut last_name = ConstVector::<u8>::new();
                    let mut getter = DirectHandle::<JSFunction>::new();
                    let mut setter = DirectHandle::<JSFunction>::new();
                    for _ in 0..num_methods {
                        let method = Self::next_method(this, false);
                        if !Decoder::ok(this as *const Decoder) {
                            break;
                        }
                        let mut function = DirectHandle::<JSFunction>::new();
                        if !Self::next_function(this).to(&raw mut function) {
                            rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        // Wrap the function to pass the JS receiver as first Wasm param.
                        let context = Factory::new_builtin_context(
                            Isolate::factory((*this).isolate),
                            DirectHandle::from_handle(Isolate::native_context((*this).isolate)),
                            METHOD_WRAPPER_CONTEXT_LENGTH,
                        );
                        Context::set_no_cell(
                            context.arrow().arrow().arrow(),
                            METHOD_WRAPPER_CONTEXT_SLOT,
                            TaggedObject::from_tagged_impl(function.deref().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        {
                            rt::local!(
                                t = JSFunctionBuilder::construct((*this).isolate, Self::method_wrapper(this), context)
                            );
                            function = DirectHandle::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(
                                t,
                                DirectHandle::from_handle(Isolate::function_with_readonly_prototype_map(
                                    (*this).isolate,
                                )),
                            )));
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
                            let bailout = Self::may_be_array_index(this, method.name);
                            // If we have pending accessors, and we're moving on to something
                            // else, install them now.
                            if (!getter.is_null() || !setter.is_null())
                                && (!method.name.eq_vector(last_name)
                                    || matches!(method.kind, PrototypesSetupMethodKind::Method)
                                    || bailout)
                            {
                                if !Self::fast_path_add_accessor_property(
                                    this, prototype, dictionary, last_name, getter, setter,
                                )
                                .to_handle(&raw mut dictionary)
                                {
                                    rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                                getter = DirectHandle::<JSFunction>::new();
                                setter = DirectHandle::<JSFunction>::new();
                            }
                            if bailout {
                                fast_path = false;
                                JSReceiver::set_properties(
                                    prototype.arrow().arrow().arrow(),
                                    TaggedUnion::from_tagged(dictionary.deref()),
                                );
                                if !Self::install_method(this, prototype, method, function) {
                                    rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                                continue;
                            }
                            if matches!(method.kind, PrototypesSetupMethodKind::Method) {
                                if !Self::fast_path_add_data_property(
                                    this,
                                    prototype,
                                    dictionary,
                                    method.name,
                                    DirectHandle::from_direct_handle_js_function(function),
                                )
                                .to_handle(&raw mut dictionary)
                                {
                                    rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                            } else if matches!(method.kind, PrototypesSetupMethodKind::Getter) {
                                getter = function;
                                last_name = method.name;
                            } else if matches!(method.kind, PrototypesSetupMethodKind::Setter) {
                                setter = function;
                                last_name = method.name;
                            }
                        } else if !Self::install_method(this, prototype, method, function) {
                            rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                    }
                    // If we used the fast path, then the extended property dictionary
                    // hasn't been installed yet, and we may still have pending accessors.
                    if fast_path {
                        if !getter.is_null() || !setter.is_null() {
                            if !Self::fast_path_add_accessor_property(
                                this, prototype, dictionary, last_name, getter, setter,
                            )
                            .to_handle(&raw mut dictionary)
                            {
                                rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                );
                            }
                        }
                        JSReceiver::set_properties(
                            prototype.arrow().arrow().arrow(),
                            TaggedUnion::from_tagged(dictionary.deref()),
                        );
                    }
                    if !Decoder::ok(this as *const Decoder) {
                        break;
                    }
                    let parent_idx_offset = Decoder::pc_offset(this as *const Decoder);
                    let parent_idx = Decoder::consume_i32v(this as *mut Decoder, c"parentidx".as_ptr());
                    if !Decoder::ok(this as *const Decoder) {
                        break;
                    }
                    if parent_idx >= 0 && (parent_idx as u32) < proto_index {
                        if prototype_is_null {
                            Isolate::throw(
                                Self::isolate(this),
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string_handle(
                                        Isolate::factory(Self::isolate(this)),
                                        MessageTemplate::CalledOnNullOrUndefined,
                                        FactoryBase::new_string_from_ascii_checked(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                            c"Object.setPrototypeOf".as_ptr(),
                                            AllocationType::Young,
                                        ),
                                    )
                                    .deref()
                                    .base
                                    .base,
                                ),
                                ptr::null_mut(),
                                false,
                            );
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        // Previous entries in the prototypes array may have been overwritten
                        // since we last saw them, so we cannot make any assumptions about them.
                        let parent = Self::prototype_by_index(this, parent_idx as u32);
                        if !JSReceiver::set_prototype(
                            Self::isolate(this),
                            prototype,
                            parent,
                            true,
                            ShouldThrow::ThrowOnError,
                        )
                        .from_maybe(&false)
                        {
                            rt::dcheck!(Isolate::has_exception(Self::isolate(this)));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                    } else if parent_idx == -1 {
                        // No parent requested.
                    } else {
                        Decoder::errorf_u32_i32_str(
                            this as *mut Decoder,
                            0,
                            c"invalid parentidx %d at data+%u".as_ptr(),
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
        if Self::has_more_functions(this) {
            Decoder::error_with_msg(this as *mut Decoder, c"unconsumed functions".as_ptr());
        }
        if Self::has_more_prototypes(this) {
            Decoder::error_with_msg(this as *mut Decoder, c"unconsumed prototypes".as_ptr());
        }
        if Decoder::more(this as *const Decoder) {
            Decoder::error_with_msg(this as *mut Decoder, c"unconsumed data".as_ptr());
        }
        if !Decoder::ok(this as *const Decoder) {
            let message = DirectHandle::from_handle(
                Factory::new_string_from_utf8(
                    Isolate::factory(Self::isolate(this)),
                    string::to_basic_string_view(WasmError::message(Decoder::error(this as *const Decoder))),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
            let error = DirectHandle::from_handle(Factory::new_error_js_function_string(
                Isolate::factory(Self::isolate(this)),
                DirectHandle::from_handle(Isolate::wasm_runtime_error_function(Self::isolate(this))),
                message,
                DirectHandle::new(),
            ));
            return Isolate::throw(
                Self::isolate(this),
                TaggedObject::from_tagged_impl(error.deref().base.base),
                ptr::null_mut(),
                false,
            );
        }
        TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
        )
    }

    #[inline]
    pub unsafe fn next_method(this: *mut Self, is_static: bool) -> PrototypesSetupMethod {
        let kind = Decoder::consume_u8(this as *mut Decoder, c"kind".as_ptr());
        if kind > 2 {
            Decoder::errorf_u32_u8_u32(
                this as *mut Decoder,
                0,
                c"invalid method kind %u at data+%u".as_ptr(),
                kind,
                Decoder::pc_offset(this as *const Decoder).wrapping_sub(1),
            );
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: ConstVector::new(),
            };
        }
        let name_length = Decoder::consume_u32v(this as *mut Decoder, c"name length".as_ptr());
        if !Decoder::ok(this as *const Decoder) {
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: ConstVector::new(),
            };
        }
        let name_start = Decoder::pc(this as *const Decoder);
        Decoder::consume_bytes(this as *mut Decoder, name_length, c"skip".as_ptr());
        if !Decoder::ok(this as *const Decoder) {
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: ConstVector::new(),
            };
        }
        PrototypesSetupMethod {
            kind: PrototypesSetupMethodKind::from_raw(kind),
            is_static,
            name: ConstVector::with_data(name_start, name_length as usize),
        }
    }

    #[inline]
    pub unsafe fn next_function(this: *mut Self) -> MaybeDirectHandle<JSFunction> {
        let maybe_func = Self::next_function_internal(this);
        if maybe_func.is_null() {
            throw_wasm_error((*this).isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
            return MaybeDirectHandle::new();
        }
        // TODO(jkummerow): Can we tighten the spec to require non-nullable arrays?
        if is_wasm_null(maybe_func.deref_object()) {
            throw_wasm_error((*this).isolate, MessageTemplate::WasmTrapNullFunc, initializer_list::new());
            return MaybeDirectHandle::new();
        }
        let funcref = cast::<WasmFuncRef, Object, _, DirectHandle<WasmFuncRef>>(maybe_func);
        let internal_function = DirectHandle::with_object(
            WasmFuncRef::internal(funcref.arrow().arrow().arrow(), IsolateForSandbox::new((*this).isolate)),
            (*this).isolate,
        );
        MaybeDirectHandle::from_direct_handle(cast::<JSFunction, JSFunction, _, DirectHandle<JSFunction>>(
            WasmInternalFunction::get_or_create_external(internal_function),
        ))
    }

    #[inline]
    pub unsafe fn next_prototype(this: *mut Self, value_was_null: *mut bool) -> MaybeDirectHandle<JSReceiver> {
        let maybe_proto = Self::next_prototype_internal(this);
        if maybe_proto.is_null() {
            throw_wasm_error((*this).isolate, MessageTemplate::WasmTrapArrayOutOfBounds, initializer_list::new());
            return MaybeDirectHandle::new();
        }
        if is_heap_object(maybe_proto.deref_object()) {
            let heap_proto = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(maybe_proto);
            if is_js_object_heap_object(heap_proto.deref_heap_object()) {
                let proto = cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(heap_proto);
                if !Map::is_prototype_map(HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject).arrow()) {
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
                *value_was_null = true;
                return MaybeDirectHandle::new();
            }
        }
        Isolate::throw(
            (*this).isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object_direct_handle(
                    Isolate::factory((*this).isolate),
                    MessageTemplate::ProtoObjectOrNull,
                    maybe_proto,
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
        MaybeDirectHandle::new()
    }

    /// Adding multiple properties is more efficient when the prototype
    /// object is in dictionary mode. ICs will transition it back to
    /// "fast" (but slow to modify) properties.
    #[inline]
    pub unsafe fn to_dictionary_mode(this: *mut Self, object: DirectHandle<JSObject>, num_properties: i32) {
        if !JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            return;
        }
        if is_js_global_proxy_heap_object(object.deref().base) {
            return;
        }
        JSObject::normalize_properties(
            (*this).isolate,
            cast::<JSObject, JSObject, _, _>(object),
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            num_properties,
            c"Wasm prototype setup".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn install_method(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        method: PrototypesSetupMethod,
        function: DirectHandle<JSFunction>,
    ) -> bool {
        let mut name = DirectHandle::<String>::new();
        if !Self::read_utf8_string(this, method.name).to(&raw mut name) {
            return false;
        }
        let mut prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut prop, false);
        PropertyDescriptor::set_configurable(&raw mut prop, true);
        if matches!(method.kind, PrototypesSetupMethodKind::Method) {
            PropertyDescriptor::set_writable(&raw mut prop, true);
            PropertyDescriptor::set_value(&raw mut prop, DirectHandle::from_direct_handle_js_function(function));
        } else if matches!(method.kind, PrototypesSetupMethodKind::Getter) {
            PropertyDescriptor::set_get(&raw mut prop, DirectHandle::from_direct_handle_js_function(function));
        } else if matches!(method.kind, PrototypesSetupMethodKind::Setter) {
            PropertyDescriptor::set_set(&raw mut prop, DirectHandle::from_direct_handle_js_function(function));
        } else {
            // Ruled out by validation.
            unreachable!();
        }
        JSReceiver::define_own_property(
            (*this).isolate,
            receiver,
            DirectHandle::from_direct_handle(name),
            &raw mut prop,
            just(ShouldThrow::ThrowOnError),
        )
        .from_maybe(&false)
    }

    /// Returns the wrapped constructor on success.
    #[inline]
    pub unsafe fn install_constructor(
        this: *mut Self,
        prototype: DirectHandle<JSReceiver>,
        wasm_function: DirectHandle<JSFunction>,
        name_vec: ConstVector<u8>,
        all_constructors: DirectHandle<Object>,
    ) -> DirectHandle<JSFunction> {
        let mut name = DirectHandle::<String>::new();
        if !Self::read_utf8_string(this, name_vec).to(&raw mut name) {
            return DirectHandle::new();
        }
        if !is_js_receiver(all_constructors.deref_object()) {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_2_args_string_direct_handle_object(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::NonObjectPropertyStoreWithProperty,
                        all_constructors,
                        name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                ptr::null_mut(),
                false,
            );
            return DirectHandle::new();
        }
        let context = Factory::new_builtin_context(
            Isolate::factory((*this).isolate),
            DirectHandle::from_handle(Isolate::native_context((*this).isolate)),
            CONSTRUCTOR_FUNCTION_CONTEXT_LENGTH,
        );
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            CONSTRUCTOR_FUNCTION_CONTEXT_SLOT,
            TaggedObject::from_tagged_impl(wasm_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let code = builtin::WasmConstructorWrapper;
        let length = JSFunction::length(wasm_function.arrow().arrow().arrow());
        let sfi = DirectHandle::from_handle(Factory::new_shared_function_info_for_builtin(
            Isolate::factory((*this).isolate),
            MaybeDirectHandle::from_direct_handle(name),
            code,
            length as i32,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        SharedFunctionInfo::set_native(sfi.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_language_mode(sfi.arrow().arrow().arrow(), LanguageMode::Strict);
        let constructor: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct((*this).isolate, sfi, context));
            DirectHandle::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(
                t,
                DirectHandle::from_handle(Isolate::function_with_readonly_prototype_map((*this).isolate)),
            )))
        };
        JSFunction::set_prototype_or_initial_map(
            constructor.arrow().arrow().arrow(),
            TaggedUnionMapJSReceiver::from_tagged(prototype.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut constructor_prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut constructor_prop, false);
        PropertyDescriptor::set_configurable(&raw mut constructor_prop, true);
        PropertyDescriptor::set_writable(&raw mut constructor_prop, true);
        PropertyDescriptor::set_value(
            &raw mut constructor_prop,
            DirectHandle::from_direct_handle_js_function(constructor),
        );
        if !JSReceiver::define_own_property(
            (*this).isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut constructor_prop,
            just(ShouldThrow::ThrowOnError),
        )
        .from_maybe(&false)
        {
            return DirectHandle::new();
        }
        let mut prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut prop, true);
        PropertyDescriptor::set_configurable(&raw mut prop, true);
        PropertyDescriptor::set_writable(&raw mut prop, true);
        PropertyDescriptor::set_value(&raw mut prop, DirectHandle::from_direct_handle_js_function(constructor));
        if !JSReceiver::define_own_property(
            (*this).isolate,
            cast::<JSReceiver, Object, _, _>(all_constructors),
            DirectHandle::from_direct_handle(name),
            &raw mut prop,
            just(ShouldThrow::ThrowOnError),
        )
        .from_maybe(&false)
        {
            return DirectHandle::new();
        }
        constructor
    }

    #[inline]
    pub unsafe fn may_be_array_index(this: *mut Self, name: ConstVector<u8>) -> bool {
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
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        mut property_dictionary: DirectHandle<NameDictionary>,
        name_vec: ConstVector<u8>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<NameDictionary> {
        let mut name = DirectHandle::<String>::new();
        if !Self::read_utf8_string(this, name_vec).to(&raw mut name) {
            return MaybeDirectHandle::new();
        }
        let mut details = PropertyDetails::with_kind(PropertyKind::Data, DONT_ENUM, PropertyCellType::Constant, 0);
        let entry = HashTable::find_entry::<
            _,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            BaseNameDictionaryShape,
        >(
            property_dictionary.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
            (*this).isolate,
            DirectHandle::<Name>::from_direct_handle(name),
        );
        if entry.is_found() {
            // This isn't expected to happen in practice, so from a performance
            // perspective it'd be fine to just bail out of the fast path; but the
            // code ends up being simpler if we just handle this and carry on.
            let old_details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
            );
            details = details.set_index(old_details.dictionary_index());
            details = details.set_cell_type(PropertyCellType::Mutable);
            Dictionary::details_at_put::<
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
                details,
            );
            Dictionary::value_at_put::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_VALUE_INDEX },
            >(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
                value.deref_object(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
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
        >(
            (*this).isolate,
            property_dictionary,
            DirectHandle::from_direct_handle(name),
            value,
            details,
            ptr::null_mut(),
        )
        .to_handle(&raw mut property_dictionary)
        {
            return MaybeDirectHandle::new();
        }
        LookupIterator::update_protector_isolate(
            (*this).isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle(name),
            MaybeDirectHandle::from_direct_handle(value),
            MaybeDirectHandle::new(),
        );
        if Name::is_interesting(name.arrow().arrow().arrow() as *mut Name, (*this).isolate) {
            NameDictionary::set_may_have_interesting_properties(property_dictionary.arrow().arrow().arrow(), true);
        }
        MaybeDirectHandle::from_direct_handle(property_dictionary)
    }

    /// This is not fully generic: it doesn't need to handle overwriting arbitrary
    /// properties, only those that the same fast path put there before.
    #[inline]
    pub unsafe fn fast_path_add_accessor_property(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        mut property_dictionary: DirectHandle<NameDictionary>,
        name_vec: ConstVector<u8>,
        getter: DirectHandle<JSFunction>,
        setter: DirectHandle<JSFunction>,
    ) -> MaybeDirectHandle<NameDictionary> {
        let mut name = DirectHandle::<String>::new();
        if !Self::read_utf8_string(this, name_vec).to(&raw mut name) {
            return MaybeDirectHandle::new();
        }
        let mut details = PropertyDetails::with_kind(PropertyKind::Accessor, DONT_ENUM, PropertyCellType::Mutable, 0);
        let pair = DirectHandle::from_handle(FactoryBase::<Factory>::new_accessor_pair(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ));
        if !getter.is_null() {
            AccessorPair::set_getter(
                pair.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(getter.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if !setter.is_null() {
            AccessorPair::set_setter(
                pair.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(setter.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let entry = HashTable::find_entry::<
            _,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            BaseNameDictionaryShape,
        >(
            property_dictionary.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
            (*this).isolate,
            DirectHandle::<Name>::from_direct_handle(name),
        );
        if entry.is_found() {
            // This isn't expected to happen in practice, so from a performance
            // perspective it'd be fine to just bail out of the fast path; but the
            // code ends up being simpler if we just handle this and carry on.
            let old_details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
            );
            details = details.set_index(old_details.dictionary_index());
            // When setting only one accessor, keep the other if it's already present.
            if getter.is_null() || setter.is_null() {
                let old_value = Dictionary::value_at::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_VALUE_INDEX },
                >(
                    property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                );
                if is_accessor_pair(old_value) {
                    let old_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(old_value);
                    if getter.is_null() && !is_null_object(AccessorPair::getter(old_pair.arrow())) {
                        AccessorPair::set_getter(
                            pair.arrow().arrow().arrow(),
                            AccessorPair::getter(old_pair.arrow()),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    if setter.is_null() && !is_null_object(AccessorPair::setter(old_pair.arrow())) {
                        AccessorPair::set_setter(
                            pair.arrow().arrow().arrow(),
                            AccessorPair::setter(old_pair.arrow()),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            Dictionary::details_at_put::<
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
                details,
            );
            Dictionary::value_at_put::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_VALUE_INDEX },
            >(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
                TaggedObject::from_tagged_impl(pair.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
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
        >(
            (*this).isolate,
            property_dictionary,
            DirectHandle::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            details,
            ptr::null_mut(),
        )
        .to_handle(&raw mut property_dictionary)
        {
            return MaybeDirectHandle::new();
        }
        LookupIterator::update_protector_isolate(
            (*this).isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle(name),
            MaybeDirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            MaybeDirectHandle::new(),
        );
        if Name::is_interesting(name.arrow().arrow().arrow() as *mut Name, (*this).isolate) {
            NameDictionary::set_may_have_interesting_properties(property_dictionary.arrow().arrow().arrow(), true);
        }
        MaybeDirectHandle::from_direct_handle(property_dictionary)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline(always)]
    pub unsafe fn next_function_internal(this: *mut Self) -> DirectHandle<Object> {
        ((**(this as *const *const PrototypesSetupVtable)).next_function_internal)(this)
    }

    #[inline(always)]
    pub unsafe fn has_more_functions(this: *mut Self) -> bool {
        ((**(this as *const *const PrototypesSetupVtable)).has_more_functions)(this)
    }

    #[inline(always)]
    pub unsafe fn next_prototype_internal(this: *mut Self) -> DirectHandle<Object> {
        ((**(this as *const *const PrototypesSetupVtable)).next_prototype_internal)(this)
    }

    #[inline(always)]
    pub unsafe fn has_more_prototypes(this: *mut Self) -> bool {
        ((**(this as *const *const PrototypesSetupVtable)).has_more_prototypes)(this)
    }

    #[inline(always)]
    pub unsafe fn prototype_by_index(this: *mut Self, index: u32) -> DirectHandle<Object> {
        ((**(this as *const *const PrototypesSetupVtable)).prototype_by_index)(this, index)
    }

    #[inline]
    pub unsafe fn method_wrapper(this: *mut Self) -> DirectHandle<SharedFunctionInfo> { (*this).method_wrapper }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupVtable {
    pub destroy: unsafe fn(*mut PrototypesSetup),
    pub delete: unsafe fn(*mut PrototypesSetup),
    pub on_first_error: unsafe fn(*mut PrototypesSetup),
    pub next_function_internal: unsafe fn(*mut PrototypesSetup) -> DirectHandle<Object>,
    pub has_more_functions: unsafe fn(*mut PrototypesSetup) -> bool,
    pub next_prototype_internal: unsafe fn(*mut PrototypesSetup) -> DirectHandle<Object>,
    pub has_more_prototypes: unsafe fn(*mut PrototypesSetup) -> bool,
    pub prototype_by_index: unsafe fn(*mut PrototypesSetup, u32) -> DirectHandle<Object>,
}

pub static PROTOTYPES_SETUP_VTABLE: rt::Const<(rt::VTable<PrototypesSetupVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrototypesSetupVtable {
        destroy: PrototypesSetup::destroy,
        delete: |p0| unsafe {
            PrototypesSetup::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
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

impl PrototypesSetupArrays {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrototypesSetup::destroy(this as *mut PrototypesSetup); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        data: ConstVector<u8>,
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
        PrototypesSetup::construct(&raw mut this as *mut PrototypesSetup, isolate, data);
        this.base.base.vptr = rt::table!(PROTOTYPES_SETUP_ARRAYS_VTABLE);
        this.prototypes = prototypes;
        this.functions = functions;
        this.prototype_index = 0;
        this.function_index = 0;
        this
    }

    #[inline]
    pub unsafe fn next_function_internal(this: *mut Self) -> DirectHandle<Object> {
        if (*this).function_index >= WasmArray::length((*this).functions.arrow().arrow().arrow()) {
            return DirectHandle::new();
        }
        WasmArray::get_element_isolate(PrototypesSetup::isolate(this as *mut PrototypesSetup), (*this).functions, {
            let v = (*this).function_index;
            (*this).function_index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn has_more_functions(this: *mut Self) -> bool {
        (*this).function_index < WasmArray::length((*this).functions.arrow().arrow().arrow())
    }

    #[inline]
    pub unsafe fn next_prototype_internal(this: *mut Self) -> DirectHandle<Object> {
        if (*this).prototype_index >= WasmArray::length((*this).prototypes.arrow().arrow().arrow()) {
            return DirectHandle::new();
        }
        WasmArray::get_element_isolate(PrototypesSetup::isolate(this as *mut PrototypesSetup), (*this).prototypes, {
            let v = (*this).prototype_index;
            (*this).prototype_index = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn has_more_prototypes(this: *mut Self) -> bool {
        (*this).prototype_index < WasmArray::length((*this).prototypes.arrow().arrow().arrow())
    }

    #[inline]
    // DCHECK_LT(index, prototypes->length());
    pub unsafe fn prototype_by_index(this: *mut Self, index: u32) -> DirectHandle<Object> {
        WasmArray::get_element_isolate(
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
            (*this).prototypes,
            index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupArraysVtable {
    pub destroy: unsafe fn(*mut PrototypesSetupArrays),
    pub delete: unsafe fn(*mut PrototypesSetupArrays),
    pub on_first_error: unsafe fn(*mut PrototypesSetupArrays),
    pub next_function_internal: unsafe fn(*mut PrototypesSetupArrays) -> DirectHandle<Object>,
    pub has_more_functions: unsafe fn(*mut PrototypesSetupArrays) -> bool,
    pub next_prototype_internal: unsafe fn(*mut PrototypesSetupArrays) -> DirectHandle<Object>,
    pub has_more_prototypes: unsafe fn(*mut PrototypesSetupArrays) -> bool,
    pub prototype_by_index: unsafe fn(*mut PrototypesSetupArrays, u32) -> DirectHandle<Object>,
}

impl rt::Destroy for PrototypesSetupArrays {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypesSetupArrays) { PrototypesSetupArrays::destroy(this) }
}

pub static PROTOTYPES_SETUP_ARRAYS_VTABLE: rt::Const<(rt::VTable<PrototypesSetupArraysVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrototypesSetupArraysVtable {
            destroy: PrototypesSetupArrays::destroy,
            delete: |p0| unsafe {
                PrototypesSetupArrays::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
            next_function_internal: PrototypesSetupArrays::next_function_internal,
            has_more_functions: PrototypesSetupArrays::has_more_functions,
            next_prototype_internal: PrototypesSetupArrays::next_prototype_internal,
            has_more_prototypes: PrototypesSetupArrays::has_more_prototypes,
            prototype_by_index: PrototypesSetupArrays::prototype_by_index,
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

impl PrototypesSetupSections {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrototypesSetup::destroy(this as *mut PrototypesSetup); }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        data: ConstVector<u8>,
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
        PrototypesSetup::construct(&raw mut this as *mut PrototypesSetup, isolate, data);
        this.base.base.vptr = rt::table!(PROTOTYPES_SETUP_SECTIONS_VTABLE);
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
    pub unsafe fn next_function_internal(this: *mut Self) -> DirectHandle<Object> {
        if (*this).function_index >= (*this).functions_end {
            return DirectHandle::new();
        }
        direct_handle_tagged::<Object, TaggedObject>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                (*this).functions.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                {
                    let v = (*this).function_index;
                    (*this).function_index = v.wrapping_add(1);
                    v
                },
            ),
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
        )
    }

    #[inline]
    pub unsafe fn has_more_functions(this: *mut Self) -> bool { (*this).function_index < (*this).functions_end }

    #[inline]
    pub unsafe fn next_prototype_internal(this: *mut Self) -> DirectHandle<Object> {
        if (*this).prototype_index >= (*this).prototypes_end {
            return DirectHandle::new();
        }
        direct_handle_tagged::<Object, TaggedObject>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                (*this).prototypes.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                {
                    let v = (*this).prototype_index;
                    (*this).prototype_index = v.wrapping_add(1);
                    v
                },
            ),
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
        )
    }

    #[inline]
    pub unsafe fn has_more_prototypes(this: *mut Self) -> bool { (*this).prototype_index < (*this).prototypes_end }

    #[inline]
    pub unsafe fn prototype_by_index(this: *mut Self, mut index: u32) -> DirectHandle<Object> {
        index = index.wrapping_add((*this).prototype_start_index);
        rt::dcheck!(index < (*this).prototypes_end);
        direct_handle_tagged::<Object, TaggedObject>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                (*this).prototypes.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index,
            ),
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetupSectionsVtable {
    pub destroy: unsafe fn(*mut PrototypesSetupSections),
    pub delete: unsafe fn(*mut PrototypesSetupSections),
    pub on_first_error: unsafe fn(*mut PrototypesSetupSections),
    pub next_function_internal: unsafe fn(*mut PrototypesSetupSections) -> DirectHandle<Object>,
    pub has_more_functions: unsafe fn(*mut PrototypesSetupSections) -> bool,
    pub next_prototype_internal: unsafe fn(*mut PrototypesSetupSections) -> DirectHandle<Object>,
    pub has_more_prototypes: unsafe fn(*mut PrototypesSetupSections) -> bool,
    pub prototype_by_index: unsafe fn(*mut PrototypesSetupSections, u32) -> DirectHandle<Object>,
}

impl rt::Destroy for PrototypesSetupSections {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypesSetupSections) { PrototypesSetupSections::destroy(this) }
}

pub static PROTOTYPES_SETUP_SECTIONS_VTABLE: rt::Const<(rt::VTable<PrototypesSetupSectionsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrototypesSetupSectionsVtable {
            destroy: PrototypesSetupSections::destroy,
            delete: |p0| unsafe {
                PrototypesSetupSections::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
            next_function_internal: PrototypesSetupSections::next_function_internal,
            has_more_functions: PrototypesSetupSections::has_more_functions,
            next_prototype_internal: PrototypesSetupSections::next_prototype_internal,
            has_more_prototypes: PrototypesSetupSections::has_more_prototypes,
            prototype_by_index: PrototypesSetupSections::prototype_by_index,
        },
    },));

pub unsafe fn get_element_segment(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmTrustedInstanceData>,
    segment_index: u32,
) -> MaybeDirectHandle<FixedArray> {
    let segment_raw = <TaggedArrayBase<FixedArray, Object>>::get(
        WasmTrustedInstanceData::element_segments(instance.arrow().arrow().arrow()).arrow()
            as *const TaggedArrayBase<FixedArray, Object>,
        segment_index,
    );
    if is_fixed_array(segment_raw) {
        return MaybeDirectHandle::<FixedArray>::with_object::<Tagged<FixedArray>>(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(segment_raw),
            isolate,
        );
    }
    let mut opt_error =
        initialize_element_segment(isolate, instance, segment_index, PrecreateExternal::PrecreateExternal);
    if opt_error.base.base.base.base.base.has_value() {
        throw_wasm_error(isolate, *optional::value_mut(&raw mut opt_error), initializer_list::new());
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::<FixedArray>::with_object::<Tagged<FixedArray>>(
        cast::<FixedArray, Object, _, Tagged<FixedArray>>(<TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::element_segments(instance.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            segment_index,
        )),
        isolate,
    )
}

/// Returns the canonical rtt map at `index`, or an arbitrary non-map value if
/// the weak slot is cleared or was never set.
pub unsafe fn canonical_rtt_map(isolate: *mut Isolate, index: u32) -> TaggedObject {
    // Slots hold a weak Map, undefined, or a cleared reference; never a Smi.
    TaggedObject::from_tagged_impl(
        make_strong_union::<HeapObject, HeapObject, TaggedHeapObject>(cast::<HeapObjectReference, MaybeObject, _, _>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                Heap::wasm_canonical_rtts(Isolate::heap_mut(isolate)).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index,
            ),
        ))
        .base,
    )
}

pub unsafe fn runtime_wasm_configure_all_prototypes(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_configure_all_prototypes_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_configure_all_prototypes_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let illegal_cast = MessageTemplate::WasmTrapIllegalCast;
    if !is_wasm_array(args.base.index(0)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    if !is_wasm_array(args.base.index(1)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    if !is_wasm_array(args.base.index(2)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    let prototypes =
        DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(0)), isolate);
    let functions =
        DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(1)), isolate);
    let data = DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(2)), isolate);
    let constructors = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
    let expected_prototypes_map =
        canonical_rtt_map(isolate, TypeCanonicalizer::PREDEFINED_ARRAY_EXTERN_REF_INDEX.base.index);
    let expected_functions_map =
        canonical_rtt_map(isolate, TypeCanonicalizer::PREDEFINED_ARRAY_FUNC_REF_INDEX.base.index);
    let expected_data_map = canonical_rtt_map(isolate, TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX.base.index);
    if HeapObject::map(prototypes.arrow().arrow().arrow() as *const HeapObject)
        .base
        .base
        .ne(expected_prototypes_map.base)
        || HeapObject::map(functions.arrow().arrow().arrow() as *const HeapObject)
            .base
            .base
            .ne(expected_functions_map.base)
        || HeapObject::map(data.arrow().arrow().arrow() as *const HeapObject).base.base.ne(expected_data_map.base)
    {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    // Arrays on the heap can move on GC, so we create an immovable copy of
    // the data we'll need to decode.
    let length = WasmArray::length(data.arrow().arrow().arrow());
    rt::scoped!(UniqueArray<u8>, immovable_data = <UniqueArray<u8>>::new());
    if length != 0 {
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_with_size(
                t.p(),
                WasmArray::element_address(data.arrow().arrow().arrow(), 0) as *const u8,
                length as usize,
            );
            UniqueArray::assign(&raw mut immovable_data, t.live());
        }
    }
    rt::scoped!(
        PrototypesSetupArrays,
        decoder = PrototypesSetupArrays::new(
            isolate,
            ConstVector::from_span_2(<UniqueArray<u8>>::as_span_u8(&raw const immovable_data)),
            prototypes,
            functions
        )
    );
    PrototypesSetup::setup_prototypes(&raw mut decoder.base, constructors)
}

pub unsafe fn runtime_wasm_configure_all_prototypes_opt(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_configure_all_prototypes_opt_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_configure_all_prototypes_opt_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let stack_buffer = args.base.index(0).base.ptr() as *mut u32;
    let constructors = DirectHandle::<Object>::with_object_object(args.base.index(1), isolate);
    let instance = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(2)),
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
    let mut prototypes_segment = DirectHandle::<FixedArray>::new();
    if !get_element_segment(isolate, instance, prototypes_segment_index).to_handle(&raw mut prototypes_segment) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if !is_in_bounds_usize(
        prototypes_start as usize,
        prototypes_length as usize,
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            prototypes_segment.arrow().arrow().arrow() as *const FixedArrayBase
        )) as usize,
    ) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapElementSegmentOutOfBounds, initializer_list::new());
    }
    let mut functions_segment = DirectHandle::<FixedArray>::new();
    if !get_element_segment(isolate, instance, functions_segment_index).to_handle(&raw mut functions_segment) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if !is_in_bounds_usize(
        functions_start as usize,
        functions_length as usize,
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            functions_segment.arrow().arrow().arrow() as *const FixedArrayBase
        )) as usize,
    ) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapElementSegmentOutOfBounds, initializer_list::new());
    }
    let segment_source = PodArrayBase::get(
        WasmTrustedInstanceData::data_segments(instance.arrow().arrow().arrow()).arrow()
            as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
        data_segment_index,
    );
    if !is_in_bounds_u32(data_start, data_length, segment_source.length()) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
    }
    let data = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(instance.arrow().arrow().arrow()))
        .sub_vector(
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
    PrototypesSetup::setup_prototypes(&raw mut decoder.base, constructors)
}

/// "Special" because the type must be in a recgroup of its own.
/// Used by "JS String Builtins".
pub unsafe fn runtime_wasm_cast_to_special_primitive_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // "Special" because the type must be in a recgroup of its own.
    // Used by "JS String Builtins".
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_cast_to_special_primitive_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_cast_to_special_primitive_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let bits = args.base.smi_value_at(1);
    let shared = args.base.smi_value_at(2);
    rt::dcheck!(bits == 8 || bits == 16);
    if args.base.index(0).base.eq(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapNullDereference, initializer_list::new());
    }
    let illegal_cast = MessageTemplate::WasmTrapIllegalCast;
    if !is_wasm_array(args.base.index(0)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    let obj = cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(0));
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
    let expected_map = canonical_rtt_map(isolate, expected.base.index);
    // If the expected_map has been cleared or never even created, then there's
    // no chance of a match anyway.
    if HeapObject::map(obj.arrow() as *const HeapObject).base.base.ne(expected_map.base) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::new());
    }
    TaggedObject::from_tagged_impl(obj.base.base)
}

/// Returns the new string if the operation succeeds.  Otherwise throws an
/// exception and returns an empty result.
pub unsafe fn runtime_wasm_string_new_wtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Returns the new string if the operation succeeds.  Otherwise throws an
    // exception and returns an empty result.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let memory = args.base.positive_smi_value_at(1);
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(2));
    let offset_double = args.base.number_value_at(3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size = number_to_uint32(args.base.index(4));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory);
    if !is_in_bounds_usize(offset, size as usize, mem_size) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    let bytes = ConstVector::with_data(
        WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory).add(offset),
        size as usize,
    );
    let result_string = MaybeDirectHandle::from_maybe_handle(Factory::new_string_from_utf8_u8_unicode_config(
        Isolate::factory(isolate),
        bytes,
        config,
        AllocationType::Young,
    ));
    if matches!(config.variant(), Utf8Variant::Utf8NoTrap) {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_try instruction should return null.
        if result_string.is_null() && !Isolate::has_exception(isolate) {
            return TaggedObject::from_tagged_impl(
                FactoryBase::<Factory>::wasm_null(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref()
                    .base
                    .base,
            );
        }
        // Fall through in case of a valid result, and in case of a pending
        // exception because the requested string was too large.
    }
    let mut result = DirectHandle::<Object>::new();
    if !result_string.to_handle_2(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        let exception = DirectHandle::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable = DirectHandle::<Name>::from_handle_symbol(FactoryBase::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::from_just_move(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate) || is_termination_exception_object(Isolate::exception(isolate)));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf8_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf8_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(0));
    let array = DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(1)), isolate);
    let start = number_to_uint32(args.base.index(2));
    let end = number_to_uint32(args.base.index(3));
    let result_string = Factory::new_string_from_utf8_wasm_array(Isolate::factory(isolate), array, start, end, config);
    if matches!(config.variant(), Utf8Variant::Utf8NoTrap) {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_array_try instruction should return null.
        if result_string.is_null() && !Isolate::has_exception(isolate) {
            return TaggedObject::from_tagged_impl(
                FactoryBase::<Factory>::wasm_null(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref()
                    .base
                    .base,
            );
        }
        // Fall through in case of a valid result, and in case of a pending
        // exception because the requested string was too large.
    }
    let mut result = DirectHandle::<Object>::new();
    if !result_string.to_handle_2(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        let exception = DirectHandle::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable = DirectHandle::<Name>::from_handle_symbol(FactoryBase::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::from_just_move(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate) || is_termination_exception_object(Isolate::exception(isolate)));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf16(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf16_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf16_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let memory = args.base.positive_smi_value_at(1);
    let offset_double = args.base.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size_in_codeunits = number_to_uint32(args.base.index(3));
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(4));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory);
    if size_in_codeunits > MAX_UINT32 / 2 || !is_in_bounds_usize(offset, (size_in_codeunits * 2) as usize, mem_size) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    if (offset & 1) != 0 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapUnalignedAccess, initializer_list::new());
    }
    let bytes = WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory).add(offset) as *const u8;
    let codeunits = bytes as *const u16;
    let mut result = DirectHandle::<Object>::new();
    if !Factory::new_string_from_two_byte_little_endian(
        Isolate::factory(isolate),
        ConstVector::with_data(codeunits, size_in_codeunits as usize),
        config,
    )
    .to_handle_2(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        let exception = DirectHandle::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable = DirectHandle::<Name>::from_handle_symbol(FactoryBase::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::from_just_move(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate) || is_termination_exception_object(Isolate::exception(isolate)));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf16_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf16_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf16_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(0)), isolate);
    let start = number_to_uint32(args.base.index(1));
    let end = number_to_uint32(args.base.index(2));
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(3));
    let mut result = DirectHandle::<Object>::new();
    if !Factory::new_string_from_utf16(Isolate::factory(isolate), array, start, end, config)
        .to_handle_2(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        let exception = DirectHandle::with_object(
            cast::<JSObject, Object, _, Tagged<JSObject>>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable = DirectHandle::<Name>::from_handle_symbol(FactoryBase::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::from_just_move(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate) || is_termination_exception_object(Isolate::exception(isolate)));
    return result.deref_object();
}

pub unsafe fn runtime_wasm_substring(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_substring_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_substring_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    let start = args.base.positive_smi_value_at(1);
    let length = args.base.positive_smi_value_at(2);
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    TaggedObject::from_tagged_impl(
        Factory::new_copied_substring(Isolate::factory(isolate), string, start, length).deref().base.base,
    )
}

pub unsafe fn runtime_wasm_substring_shared(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_substring_shared_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_substring_shared_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    let start = args.base.positive_smi_value_at(1);
    let length = args.base.positive_smi_value_at(2);
    // TSAN_ACQUIRE has been called in the Torque builtin.

    TaggedObject::from_tagged_impl(
        Factory::new_copied_substring_shared(Isolate::factory(isolate), string, start, length).deref().base.base,
    )
}

/// Returns the new string if the operation succeeds.  Otherwise traps.
pub unsafe fn runtime_wasm_string_const(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Returns the new string if the operation succeeds.  Otherwise traps.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_const_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_const_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    const { assert!(V8_MAX_WASM_STRING_LITERALS - 0 <= Smi::MAX_VALUE as usize - 0) };
    let index = args.base.positive_smi_value_at(1);
    // DCHECK_LT(index, trusted_instance_data->module()->stringref_literals.size());
    let literal = vector::index(
        &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow())).stringref_literals,
        index as usize,
    );
    let module_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(trusted_instance_data.arrow()));
    let string_bytes =
        module_bytes.sub_vector((*literal).source.offset() as usize, (*literal).source.end_offset() as usize);
    // TODO(12868): No need to re-validate WTF-8.  Also, result should be cached.
    TaggedObject::from_tagged_impl(
        Factory::new_string_from_utf8_u8(
            Isolate::factory(isolate),
            string_bytes,
            Utf8Variant::Wtf8,
            AllocationType::Young,
        )
        .to_handle_checked()
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_wasm_string_new_segment_wtf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_segment_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_segment_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let segment_index = args.base.positive_smi_value_at(1);
    let offset = args.base.positive_smi_value_at(2);
    let length = args.base.positive_smi_value_at(3);
    let variant = Utf8Variant::from_raw(args.base.positive_smi_value_at(4) as u8);
    let segment_source = PodArrayBase::get(
        WasmTrustedInstanceData::data_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
            as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
        segment_index,
    );
    if !is_in_bounds_u32(offset, length, segment_source.length()) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapDataSegmentOutOfBounds, initializer_list::new());
    }
    let source =
        NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()))
            .sub_vector(
                segment_source.offset().wrapping_add(offset) as usize,
                segment_source.offset().wrapping_add(offset).wrapping_add(length) as usize,
            );
    let result = MaybeDirectHandle::from_maybe_handle(Factory::new_string_from_utf8_u8(
        Isolate::factory(isolate),
        source,
        variant,
        AllocationType::Young,
    ));
    if matches!(variant, Utf8Variant::Utf8NoTrap) {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_array_try instruction should return null.
        // Only instructions from the stringref proposal can set variant
        // Utf8NoTrap, so WasmNull is appropriate here.
        if result.is_null() && !Isolate::has_exception(isolate) {
            return TaggedObject::from_tagged_impl(
                FactoryBase::<Factory>::wasm_null(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref()
                    .base
                    .base,
            );
        }
        // Fall through in case of a valid result, and in case of a pending
        // exception because the requested string was too large.
    }
    return_result_or_failure!(isolate, result, String);
}

/// TODO(12868): Consider unifying with api.cc:String::utf8_length.
pub unsafe fn measure_wtf8_u8(wtf16: ConstVector<u8>) -> u32 {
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

pub unsafe fn measure_wtf8_u16(wtf16: ConstVector<u16>) -> u32 {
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

rt::forward!(ConstVector<u8> as MeasureWtf8: measure_wtf8(wtf16: Self) -> u32 = measure_wtf8_u8);
rt::forward!(ConstVector<u16> as MeasureWtf8: measure_wtf8(wtf16: Self) -> u32 = measure_wtf8_u16);

pub unsafe fn measure_wtf8_isolate(isolate: *mut Isolate, mut string: DirectHandle<String>) -> u32 {
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
    // DCHECK(content.is_flat());
    if FlatContent::is_one_byte(&raw const content) {
        measure_wtf8_u8(FlatContent::to_one_byte_vector(&raw const content))
    } else {
        measure_wtf8_u16(FlatContent::to_uc16_vector(&raw const content))
    }
}

// DCHECK(wtf16.size() < std::numeric_limits<size_t>::max() / unibrow::Utf8::MAX8_BIT_CODE_UNIT_SIZE);
pub unsafe fn max_encoded_size(wtf16: ConstVector<u8>) -> usize {
    wtf16.size().wrapping_mul(Utf8::MAX8_BIT_CODE_UNIT_SIZE as usize)
}

rt::forward!(ConstVector<u8> as MaxEncodedSize: max_encoded_size(wtf16: Self) -> usize = max_encoded_size);

// DCHECK(wtf16.size() < std::numeric_limits<size_t>::max() / unibrow::Utf8::MAX16_BIT_CODE_UNIT_SIZE);
pub unsafe fn max_encoded_size_u16(wtf16: ConstVector<u16>) -> usize {
    wtf16.size().wrapping_mul(Utf8::MAX16_BIT_CODE_UNIT_SIZE as usize)
}

rt::forward!(ConstVector<u16> as MaxEncodedSize: max_encoded_size(wtf16: Self) -> usize = max_encoded_size_u16);

pub unsafe fn has_unpaired_surrogate(wtf16: ConstVector<u8>) -> bool { false }

rt::forward!(ConstVector<u8> as HasUnpairedSurrogate: has_unpaired_surrogate(wtf16: Self) -> bool = has_unpaired_surrogate);

pub unsafe fn has_unpaired_surrogate_u16(wtf16: ConstVector<u16>) -> bool {
    Utf16::has_unpaired_surrogate(wtf16.begin(), wtf16.size())
}

rt::forward!(ConstVector<u16> as HasUnpairedSurrogate: has_unpaired_surrogate(wtf16: Self) -> bool = has_unpaired_surrogate_u16);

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
    wtf16: ConstVector<T>,
    variant: Utf8Variant,
    message: *mut MessageTemplate,
    out_of_bounds: MessageTemplate,
) -> i32
where
    ConstVector<T>: MaxEncodedSize + MeasureWtf8 + HasUnpairedSurrogate,
    Utf8: Encode<T>,
{
    // The first check is a quick estimate to decide whether the second check
    // is worth the computation.
    if !is_in_bounds_usize(offset, <ConstVector<T> as MaxEncodedSize>::max_encoded_size(wtf16), bytes.size())
        && !is_in_bounds_usize(offset, <ConstVector<T> as MeasureWtf8>::measure_wtf8(wtf16) as usize, bytes.size())
    {
        *message = out_of_bounds;
        return -1;
    }
    let mut replace_invalid = false;
    match variant {
        Utf8Variant::Wtf8 => {}
        Utf8Variant::Utf8 => {
            if <ConstVector<T> as HasUnpairedSurrogate>::has_unpaired_surrogate(wtf16) {
                *message = MessageTemplate::WasmTrapStringIsolatedSurrogate;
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
        string: ConstVector<Char>,
        buffer: *mut i8,
        capacity: usize,
        write_null: bool,
        replace_invalid_utf8: bool,
    ) -> EncodingResult;
}

pub unsafe fn encode_wtf8_isolate(
    isolate: *mut Isolate,
    variant: Utf8Variant,
    mut string: DirectHandle<String>,
    get_writable_bytes: impl Fn(DisallowGarbageCollection) -> Vector<i8> + Copy,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> TaggedObject {
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    let mut message = MessageTemplate::None;
    let written: i32 = {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
        let dst: Vector<i8> = get_writable_bytes(no_gc);
        if FlatContent::is_one_byte(&raw const content) {
            encode_wtf8(
                dst,
                offset,
                FlatContent::to_one_byte_vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        } else {
            encode_wtf8(
                dst,
                offset,
                FlatContent::to_uc16_vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        }
    };
    if written < 0 {
        // DCHECK_NE(message, MessageTemplate::kNone);
        return throw_wasm_error(isolate, message, initializer_list::new());
    }
    FactoryBase::<Factory>::new_number_from_int(Isolate::factory(isolate) as *mut FactoryBase<Factory>, written)
        .deref_2()
        .base
}

/// Used for storing the name of a string-constants imports module off the heap.
/// Defined here to be able to make use of the helper functions above.
pub unsafe fn to_utf8_lossy(isolate: *mut Isolate, string: DirectHandle<String>, out: *mut string) {
    let utf8_length = measure_wtf8_isolate(isolate, string);
    let no_gc = DisallowGarbageCollection::new();
    string::resize(out, utf8_length as usize);
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
    // DCHECK(content.is_flat());
    let error_cant_happen: *mut MessageTemplate = ptr::null_mut();
    let oob_cant_happen = MessageTemplate::Invalid;
    if FlatContent::is_one_byte(&raw const content) {
        encode_wtf8(
            Vector::with_data(string::data_mut_i8(out), string::size(out)),
            0,
            FlatContent::to_one_byte_vector(&raw const content),
            TO_UTF8_LOSSY_VARIANT,
            error_cant_happen,
            oob_cant_happen,
        );
    } else {
        encode_wtf8(
            Vector::with_data(string::data_mut_i8(out), string::size(out)),
            0,
            FlatContent::to_uc16_vector(&raw const content),
            TO_UTF8_LOSSY_VARIANT,
            error_cant_happen,
            oob_cant_happen,
        );
    }
}

pub const TO_UTF8_LOSSY_VARIANT: Utf8Variant = Utf8Variant::LossyUtf8;

pub unsafe fn runtime_wasm_string_measure_utf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_measure_utf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_measure_utf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    let length: u32 = {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
        // DCHECK(content.is_flat());
        if FlatContent::is_one_byte(&raw const content) {
            measure_wtf8_u8(FlatContent::to_one_byte_vector(&raw const content))
        } else {
            let code_units = FlatContent::to_uc16_vector(&raw const content);
            if Utf16::has_unpaired_surrogate(code_units.begin(), code_units.size()) {
                return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
            } else {
                measure_wtf8_u16(code_units)
            }
        }
    };
    FactoryBase::<Factory>::new_number_from_uint::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
    )
    .deref_2()
    .base
}

pub unsafe fn runtime_wasm_string_measure_wtf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_measure_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_measure_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    let length = measure_wtf8_isolate(isolate, string);
    FactoryBase::<Factory>::new_number_from_uint::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
    )
    .deref_2()
    .base
}

pub unsafe fn runtime_wasm_string_encode_wtf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(5, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let memory = args.base.positive_smi_value_at(1);
    let utf8_variant_value = args.base.positive_smi_value_at(2);
    let string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(3)), isolate);
    let offset_double = args.base.number_value_at(4);
    let offset: usize = rt::f64_to_usize(offset_double);
    rt::dcheck!(utf8_variant_value <= Utf8Variant::LAST_UTF8_VARIANT as u32);
    let utf8_variant = Utf8Variant::from_raw(utf8_variant_value as u8);
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::with_data(
            WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow().arrow().arrow(), memory) as *mut i8,
            WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow().arrow().arrow(), memory),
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

pub unsafe fn wasm_string_encode_wtf8_array_impl(
    isolate: *mut Isolate,
    utf8_variant_value: u32,
    string: DirectHandle<String>,
    array: DirectHandle<WasmArray>,
    start: u32,
) -> TaggedObject {
    rt::dcheck!(utf8_variant_value <= Utf8Variant::LAST_UTF8_VARIANT as u32);
    let utf8_variant = Utf8Variant::from_raw(utf8_variant_value as u8);
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::with_data(
            WasmArray::element_address(array.arrow().arrow().arrow(), 0) as *mut i8,
            WasmArray::length(array.arrow().arrow().arrow()) as usize,
        )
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf8_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let utf8_variant_value = args.base.positive_smi_value_at(0);
    let string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(1)), isolate);
    let array = DirectHandle::with_object(cast::<WasmArray, Object, _, Tagged<WasmArray>>(args.base.index(2)), isolate);
    let start = number_to_uint32(args.base.index(3));
    wasm_string_encode_wtf8_array_impl(isolate, utf8_variant_value, string, array, start)
}

pub unsafe fn runtime_wasm_string_to_utf8_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_to_utf8_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_to_utf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    let shared = args.base.smi_value_at(1);
    let length = measure_wtf8_isolate(isolate, string);
    let elem_size: i32 = 1;
    if length > WasmArray::max_length_u32(elem_size as u32) as u32 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapArrayTooLarge, initializer_list::new());
    }
    rt::local!(initial_value = WasmValue::construct(0));
    let rtts = Heap::wasm_canonical_rtts(Isolate::heap_mut(isolate));
    // This function can only get called from Wasm code, so we can safely assume
    // that the canonical RTT is still around.
    let map = DirectHandle::with_object(
        cast::<Map, HeapObject, _, Tagged<Map>>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                rtts.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                if shared != 0 {
                    TypeCanonicalizer::PREDEFINED_ARRAY_I8_SHARED_INDEX.base.index
                } else {
                    TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX.base.index
                },
            )
            .base
            .get_heap_object_assume_weak_weak(),
        ),
        isolate,
    );
    let allocation: AllocationType = if shared != 0 { AllocationType::SharedOld } else { AllocationType::Young };
    let array = Factory::new_wasm_array(
        Isolate::factory(isolate),
        WASM_I8.to_value_type(),
        length,
        *initial_value,
        map,
        allocation,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::with_data(WasmArray::element_address(array.arrow().arrow().arrow(), 0) as *mut i8, length as usize)
    };
    encode_wtf8_isolate(isolate, Utf8Variant::LossyUtf8, string, get_writable_bytes, 0, MessageTemplate::None);
    // DCHECK(IsNumber(write_result) && Object::number_value(write_result) == length);
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

pub unsafe fn runtime_wasm_string_encode_wtf16(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf16_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf16_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(6, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let memory = args.base.positive_smi_value_at(1);
    let string = cast::<String, Object, _, Tagged<String>>(args.base.index(2));
    let offset_double = args.base.number_value_at(3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let start = args.base.positive_smi_value_at(4);
    let length = args.base.positive_smi_value_at(5);
    // DCHECK(base::is_in_bounds<uint32_t>(start, length, string->length()));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory);
    const { assert!(String::MAX_LENGTH as usize <= usize::MAX / size_of::<u16>()) };
    if !is_in_bounds_usize(offset, length as usize * size_of::<u16>(), mem_size) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    if (offset & 1) != 0 {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapUnalignedAccess, initializer_list::new());
    }
    let dst = WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory).add(offset) as *mut u16;
    String::write_to_flat(string, dst, start, length);
    // Unused.
    TaggedObject::from_tagged_impl(Smi::zero().base)
}

pub unsafe fn runtime_wasm_string_as_wtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_as_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_as_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    let wtf8_length = measure_wtf8_isolate(isolate, string);
    let array = DirectHandle::from_handle(FactoryBase::<Factory>::new_byte_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        wtf8_length,
        AllocationType::Young,
        AllocationAlignment::TaggedAligned,
    ));
    let utf8_variant = Utf8Variant::Wtf8;
    let get_writable_bytes = move |_: DisallowGarbageCollection| {
        Vector::with_data(
            <PrimitiveArrayBase<ByteArray, u8>>::begin(
                array.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut i8,
            wtf8_length as usize,
        )
    };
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_view_wtf8_encode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_view_wtf8_encode_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(7, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0));
    let utf8_variant_value = args.base.positive_smi_value_at(1);
    let array = DirectHandle::with_object(cast::<ByteArray, Object, _, Tagged<ByteArray>>(args.base.index(2)), isolate);
    let addr_double = args.base.number_value_at(3);
    let addr: usize = rt::f64_to_usize(addr_double);
    let start = number_to_uint32(args.base.index(4));
    let end = number_to_uint32(args.base.index(5));
    let memory = args.base.positive_smi_value_at(6);
    rt::dcheck!(utf8_variant_value <= Utf8Variant::LAST_UTF8_VARIANT as u32);
    rt::dcheck!(start <= end);
    // DCHECK(base::is_in_bounds<size_t>(start, end - start, array->ulength().value()));
    let utf8_variant = Utf8Variant::from_raw(utf8_variant_value as u8);
    let length = end.wrapping_sub(start) as usize;
    if !is_in_bounds_usize(addr, length, WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory)) {
        return throw_wasm_error(isolate, MessageTemplate::WasmTrapMemOutOfBounds, initializer_list::new());
    }
    let memory_start = WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory);
    let src = <PrimitiveArrayBase<ByteArray, u8>>::begin(
        array.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
    )
    .offset(start as isize) as *const u8;
    let dst = memory_start.add(addr);
    rt::scoped!(vector<usize, allocator<usize>>, surrogates = vector::<usize, allocator<usize>>::new());
    if !matches!(utf8_variant, Utf8Variant::Wtf8) {
        Wtf8::scan_for_surrogates(ConstVector::with_data(src, length), &raw mut surrogates);
        if matches!(utf8_variant, Utf8Variant::Utf8) && !vector::empty(&raw const surrogates) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapStringIsolatedSurrogate,
                initializer_list::new(),
            );
        }
    }
    mem_copy(dst as *mut rt::c_void, src as *const rt::c_void, length);
    for surrogate in rt::values(vector::begin_mut(&raw mut surrogates).__i, vector::end_mut(&raw mut surrogates).__i) {
        rt::dcheck!(surrogate < length);
        rt::dcheck!(matches!(utf8_variant, Utf8Variant::LossyUtf8));
        Utf8::encode(dst.add(surrogate) as *mut i8, Utf8::BAD_CHAR, 0, false);
    }
    // Unused.
    TaggedObject::from_tagged_impl(TaggedSmi::with_ptr(0).base)
}

pub unsafe fn runtime_wasm_string_view_wtf8_slice(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_view_wtf8_slice_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_view_wtf8_slice_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::with_object(cast::<ByteArray, Object, _, Tagged<ByteArray>>(args.base.index(0)), isolate);
    let start = number_to_uint32(args.base.index(1));
    let end = number_to_uint32(args.base.index(2));
    rt::dcheck!(start < end);
    // DCHECK(base::is_in_bounds<size_t>(start, end - start, array->ulength().value()));
    // This can't throw because the result can't be too long if the input wasn't,
    // and encoding failures are ruled out too because {start}/{end} are aligned.
    TaggedObject::from_tagged_impl(
        Factory::new_string_from_utf8_byte_array(
            Isolate::factory(isolate),
            array,
            start,
            end,
            Utf8Variant::Wtf8,
            AllocationType::Young,
        )
        .to_handle_checked()
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_wasm_string_from_code_point(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_from_code_point_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_from_code_point_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let code_point = number_to_uint32(args.base.index(0));
    let shared = args.base.smi_value_at(1);
    // `lookup_single_character_string_from_code` might return an internalized string
    // if `code_point` is not one-byte, which is not shared.
    if (shared == 0 && code_point <= Utf16::MAX_NON_SURROGATE_CHAR_CODE)
        || (shared != 0 && code_point <= String::MAX_ONE_BYTE_CHAR_CODE as u32)
    {
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::lookup_single_character_string_from_code(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                code_point as u16,
            )
            .deref()
            .base
            .base,
        );
    }
    if code_point > 0x10FFFF {
        // Allocate a new number to preserve the to-uint conversion (e.g. if
        // args[0] == -1, we want the error message to report 4294967295).
        return throw_wasm_error(
            isolate,
            MessageTemplate::InvalidCodePoint,
            initializer_list::of(&[DirectHandle::<Object>::from_handle_number(
                FactoryBase::<Factory>::new_number_from_uint::<{ AllocationType::Young as u8 }, Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    code_point,
                ),
            )]),
        );
    }
    if shared != 0 && code_point <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        let result = DirectHandle::from_handle(
            FactoryBase::new_raw_shared_two_byte_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1)
                .to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        copy_chars_u32(SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc), &raw const code_point, 1);
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    let mut char_buffer: [u16; 2] = [Utf16::lead_surrogate(code_point), Utf16::trail_surrogate(code_point)];
    let result = DirectHandle::from_handle(
        (if shared != 0 {
            FactoryBase::new_raw_shared_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                rt::len(&raw const char_buffer) as u32,
            )
        } else {
            FactoryBase::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                rt::len(&raw const char_buffer) as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
        })
        .to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    copy_chars_u16_u16(
        SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
        &raw mut char_buffer as *const u16,
        arraysize!(char_buffer),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_wasm_string_hash(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_hash_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_hash_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let string = cast::<String, Object, _, Tagged<String>>(args.base.index(0));
    let hash = Name::ensure_hash(string.arrow() as *mut Name);
    TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base)
}

pub unsafe fn runtime_wasm_string_add_no_map_check_shared(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_add_no_map_check_shared_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_add_no_map_check_shared_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(0)), isolate);
    let right = DirectHandle::with_object(cast::<String, Object, _, Tagged<String>>(args.base.index(1)), isolate);
    let mut result = DirectHandle::<String>::new();
    if Factory::wasm_string_add_shared(Isolate::factory(isolate), left, right).to_handle(&raw mut result) {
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // For cont.new: this initializes the continuation with a new stack and with the
    // given function reference, such that calling "resume" on it will call the
    // function on the new stack.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_continuation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_continuation_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::with_object(
        trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(args.base.index(0)),
        isolate,
    );
    let func_ref =
        DirectHandle::with_object(cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(args.base.index(1)), isolate);
    let sig_id = CanonicalTypeIndex { base: TypeIndex { index: args.base.smi_value_at(2) as u32 } };
    rt::scoped!(unique_ptr<StackMemory, default_delete<StackMemory>>, stack = StackPool::get_or_allocate(Isolate::stack_pool(isolate)));
    let stack_obj = Factory::new_wasm_stack_object(Isolate::factory(isolate), stack.get());
    let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id);
    let pair { first: arg_buffer_size, second: alignment } =
        get_buffer_size_and_alignment_for(Signature::parameters(sig as *const Signature<CanonicalValueType>));
    (*StackMemory::jmpbuf(stack.arrow())).fp = NULL_ADDRESS;
    let arg_buffer =
        round_down_usize(StackMemory::base(stack.arrow()).wrapping_sub(arg_buffer_size as usize), alignment as isize);
    StackMemory::set_arg_buffer(stack.arrow(), arg_buffer);
    (*StackMemory::jmpbuf(stack.arrow())).sp = arg_buffer;
    // Return address slot. The wrapper returns by switching to the parent
    // jump buffer and does not actually use this slot, but it is read by the
    // profiler.
    let p = &raw mut (*StackMemory::jmpbuf(stack.arrow())).sp;
    *p = (*p).wrapping_sub(SYSTEM_POINTER_SIZE as usize);
    *memory::<usize>((*StackMemory::jmpbuf(stack.arrow())).sp) = NULL_ADDRESS;
    (*StackMemory::jmpbuf(stack.arrow())).state = StackState::Suspended;
    (*StackMemory::jmpbuf(stack.arrow())).stack_limit = StackMemory::jslimit(stack.arrow());
    (*StackMemory::jmpbuf(stack.arrow())).is_on_central_stack = false;
    (*StackMemory::jmpbuf(stack.arrow())).parent = ptr::null_mut();
    StackMemory::set_index(stack.arrow(), VectorStackMemory::size(Isolate::wasm_stacks(isolate)));
    // TODO(thibaudm): Store the WasmCodePointer instead.
    let key = StackEntryWrapperCacheKey::new(sig);
    rt::scoped!(
        shared_ptr<WasmWrapperHandle>,
        wrapper = WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::get_compiled(
            get_wasm_stack_entry_wrapper_cache()
                as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
            isolate,
            key
        )
    );
    (*StackMemory::jmpbuf(stack.arrow())).pc = WasmCode::instruction_start(WasmWrapperHandle::code(wrapper.arrow()));
    NativeModule::register_stack_entry_wrapper(
        WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()),
        <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper),
    );
    StackMemory::set_param_types(stack.arrow(), Signature::parameters(sig as *const Signature<CanonicalValueType>));
    StackMemory::set_signature_id(stack.arrow(), CanonicalSig::index(sig));
    let cont = Factory::new_wasm_continuation_object(Isolate::factory(isolate), stack_obj);
    // Set the references after the heap allocation, so that they are not
    // immediately stale from a potential GC.
    StackMemory::set_func_ref(stack.arrow(), func_ref.deref());
    StackMemory::set_current_continuation(stack.arrow(), cont.deref());
    StackMemory::set_stack_obj(stack.arrow(), stack_obj.deref());
    VectorStackMemory::emplace_back_with_arg(Isolate::wasm_stacks(isolate), &raw mut stack);
    TaggedObject::from_tagged_impl(cont.deref().base.base)
}

pub unsafe fn runtime_wasm_type_assertion_failed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_type_assertion_failed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_type_assertion_failed_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    // The "FuzzerSecurityIssueHigh" is needed to label crashes of this as
    // security issues in ClusterFuzz.
    fatal!(c"[FuzzerSecurityIssueHigh] Wasm type assertion violation")
}
