// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-wasm.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{NULL_ADDRESS, SMI_MAX_VALUE};
use crate::include::v8_maybe::{Maybe, just_move};
use crate::lib::atomic::{AtomicBasePerThreadSynchState, MEMORY_ORDER_RELAXED};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrStackMemory, make_shared_2, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::UnorderedSetU32;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorStackMemory, VectorWasmElemSegment, VectorWasmExport,
    VectorWasmFunction, VectorWasmStringRefLiteral,
};
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, SharedFlagTag};
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::logging::{check, check_3, fatal, unreachable};
use crate::src::base::macros::{arraysize, round_down_usize};
use crate::src::base::memory::memory;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::vector::{ConstVector, Vector, vector_of_initializer_list};
use crate::src::builtins::data_view_ops::{DataViewOp, to_string};
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, ArgumentsType, DONT_ADAPT, LanguageMode, MAX_UINT32,
    RELEASE_STORE, SYSTEM_POINTER_SIZE, ShouldThrow, StoreOrigin,
};
use crate::src::common::message_template::{MessageTemplate, message_template_from_int};
use crate::src::common::ptr_compr::MainCage;
use crate::src::debug::debug::{Debug, DebugScope};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frames::{
    FirstStackOnly, FrameSummaries, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameType, WasmFrame,
    WasmFrameVtable,
};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexManagedObjectWaitList, WaitWasmManagedObject};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, return_result_or_failure_2};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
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
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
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
use crate::src::objects::internal_index::InternalIndex;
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
use crate::src::objects::string::{FlatContent, SeqTwoByteString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedHeapObjectReference, TaggedJSObjectOrUndefined, TaggedJSReceiver,
    TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedUnion, make_strong_union,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    Union, UnionFixedArrayBaseSwissNameDictionary, UnionHeapNumberBigInt, UnionHeapNumberFunctionTemplateInfo,
    UnionHeapObject, UnionHeapObjectWeakHeapObject, UnionMapTheHole,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::{Encode, UnicodeConfig, Utf16, Utf8, Utf8Variant, Wtf8};
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u32, mem_copy, mem_move};
use crate::src::utils::utils::print_f;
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
    MAX_CONFIGURE_ALL_METHODS, MAX_CONFIGURE_ALL_STATIC_PROPERTIES, V8_MAX_WASM_TABLE_SIZE,
};
use crate::src::wasm::wasm_module::{
    WasmModule, WireBytesRef, declared_function_index, jump_table_offset, num_feedback_slots,
};
use crate::src::wasm::wasm_objects::{
    CONSTRUCTOR_FUNCTION_CONTEXT_LENGTH, CONSTRUCTOR_FUNCTION_CONTEXT_SLOT, METHOD_WRAPPER_CONTEXT_LENGTH,
    METHOD_WRAPPER_CONTEXT_SLOT, UnshareStringsMode, WasmArray, WasmCustomMap, WasmDispatchTable, WasmExceptionPackage,
    WasmExceptionTag, WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmImportData, WasmInstanceObject,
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

/// TODO(13036): See if we can find a way to have the stack walker visit
/// tagged values being passed from Wasm to runtime functions. In the meantime,
/// disallow access to safe-looking-but-actually-unsafe stack-backed handles
/// and thereby force manual creation of safe handles (backed by HandleScope).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeArgumentsWithoutHandles {
    pub base: Arguments<{ ArgumentsType::Runtime as i32 }>,
}

impl RuntimeArgumentsWithoutHandles {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
        Self { base: Arguments::<{ ArgumentsType::Runtime as i32 }>::new(length, arguments) }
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
        StackFrameIterator::construct_with_t_and_first_stack_only(
            &raw mut (*this).frame_iterator,
            isolate,
            Isolate::thread_local_top(isolate),
            FirstStackOnly { _empty: 0 },
        );
        // We skip at least one frame.
        for type_ in rt::values(skipped_frame_types.begin(), skipped_frame_types.end()) {
            StackFrameIterator::advance(&raw mut (*this).frame_iterator);
        }
        // Type check the frame where the iterator stopped now.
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
    let error_obj = DirectHandle::<JSObject>::from_handle(Factory::new_wasm_runtime_error_with_args(
        Isolate::factory(isolate),
        message,
        vector_of_initializer_list::<DirectHandle<Object>>(args),
    ));
    JSObject::add_property(
        isolate,
        error_obj,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        NONE,
    );
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(error_obj.deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn runtime_wasm_wasm_to_js_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_wasm_to_js_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_wasm_to_js_object_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_extern_convert_any_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_extern_convert_any_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_js_to_wasm_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_js_to_wasm_object_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::with_object_object(args.base.index(0), isolate);
    // Make sure ValueType fits properly in a Smi.
    let raw_type = args.base.smi_value_at(1);
    let expected = CanonicalValueType::from_raw_bit_field(raw_type as u32);
    let mut error_message = std::ptr::null::<i8>();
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
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    };
    ret_
}

pub unsafe fn runtime_wasm_memory_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_memory_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_memory_grow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    // {memory_index} and {delta_pages} are checked to be positive Smis in the
    // WasmMemoryGrow builtin which calls this runtime function.
    let memory_index = args.base.positive_smi_value_at(1);
    let delta_pages = args.base.positive_smi_value_at(2);
    let memory_object = DirectHandle::<WasmMemoryObject>::with_object(
        WasmTrustedInstanceData::memory_object(trusted_instance_data.arrow(), memory_index as i32),
        isolate,
    );
    let ret_ = WasmMemoryObject::grow(isolate, memory_object, delta_pages, GrowMode::GrowBy);
    // The WasmMemoryGrow builtin which calls this runtime function expects us to
    // always return a Smi.
    TaggedObject::from_tagged_impl(Smi::from_int(ret_).base)
}

/// Determines the trap message for trap handler traps by decoding the
/// instruction at the faulting bytecode position when MessageTemplate::kNone is
/// passed.
pub unsafe fn determine_trap_handler_message(isolate: *mut Isolate) -> MessageTemplate {
    rt::local!(
        frame_finder = FrameFinder::construct(
            isolate,
            initializer_list::<u32> {
                __begin: &[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK] as *const [StackFrameType; 2]
                    as *const StackFrameType,
                __size: 2
            }
        )
    );
    let frame = FrameFinder::frame(frame_finder);
    let pos: i32 = ((**(frame as *const *const WasmFrameVtable)).position)(frame);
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
        {
            rt::temp!(t, Decoder);
            Decoder::construct(t.p(), wire_bytes, 0);
            op = Decoder::read_prefixed_opcode_no_validation_tag(t.live(), wire_bytes.begin().offset(pos as isize))
                .first;
        }
        // shared-everything atomic instructions.
        if op as i32 >= 0xFE4F || op == EXPR_ARRAY_WAIT {
            message = MessageTemplate::WasmTrapNullDereference;
        }
    }
    message
}

pub unsafe fn runtime_throw_wasm_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
    let mut message = message_template_from_int(args.base.smi_value_at(0));
    if matches!(message, MessageTemplate::None) {
        message = determine_trap_handler_message(isolate);
    }
    throw_wasm_error(isolate, message, initializer_list::<DirectHandle<Object>>::new())
}

pub unsafe fn runtime_throw_wasm_stack_overflow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_stack_overflow_impl(args, isolate).base.ptr()
}

#[inline(always)]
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_js_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_js_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::WasmTrapJSTypeError).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_throw_wasm_jspi_suspend_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_jspi_suspend_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_jspi_suspend_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut message = MessageTemplate::WasmSuspendJSFrames;
    let suspender = IsolateData::active_suspender(Isolate::isolate_data_mut(isolate));
    if is_undefined(WasmSuspenderObject::resume(suspender.arrow()).base) {
        // We are not within a valid "WebAssembly.promising" scope. This is either a
        // suspender created for a non-promising export call under the stress mode,
        // or the sentinel suspender representing the initial stack.
        // Throw with a more precise error message.
        message = MessageTemplate::WasmSuspendError;
    }
    let error_obj =
        DirectHandle::<JSObject>::from_handle(Factory::new_wasm_suspend_error(Isolate::factory(isolate), message));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(error_obj.deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn runtime_throw_wasm_fx_suspend_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_throw_wasm_fx_suspend_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_wasm_fx_suspend_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message = MessageTemplate::WasmFXSuspendError;
    let error_obj =
        DirectHandle::<JSObject>::from_handle(Factory::new_wasm_suspend_error(Isolate::factory(isolate), message));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(error_obj.deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn runtime_wasm_throw_range_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_range_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_range_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_range_error(Isolate::factory(isolate), message_id).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_wasm_throw_data_view_type_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_data_view_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_data_view_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    let op = DataViewOp::data_view_op(Isolate::error_message_param(isolate));
    let op_name = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        to_string(op),
        AllocationType::Young,
    ));
    let value = DirectHandle::<Object>::with_object_object(args.base.index(1), isolate);
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_args_and_args_object_direct_handle::<String>(
                Isolate::factory(isolate),
                message_id,
                op_name,
                value,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_wasm_throw_data_view_detached_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_data_view_detached_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_data_view_detached_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    let op = DataViewOp::data_view_op(Isolate::error_message_param(isolate));
    let op_name = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        to_string(op),
        AllocationType::Young,
    ));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                Isolate::factory(isolate),
                message_id,
                op_name,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_wasm_throw_type_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_type_error_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = message_template_from_int(args.base.smi_value_at(0));
    let arg = DirectHandle::<Object>::with_object_object(args.base.index(1), isolate);
    if is_smi_object(arg.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), message_id).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    } else {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(Isolate::factory(isolate), message_id, arg).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
}

pub unsafe fn runtime_wasm_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_throw_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(2),
        );
    let context = <Tagged<Context>>::from_tagged::<NativeContext>(WasmTrustedInstanceData::native_context(
        trusted_instance_data.arrow(),
    ));
    Isolate::set_context(isolate, context);
    let tag = DirectHandle::<WasmExceptionTag>::with_object(
        cast::<TaggedObject, Tagged<WasmExceptionTag>, WasmExceptionTag, Object>(args.base.index(0)),
        isolate,
    );
    let values = DirectHandle::<FixedArray>::with_object(
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(args.base.index(1)),
        isolate,
    );
    let js_tag =
        cast::<Tagged<JSObject>, Tagged<WasmTagObject>, WasmTagObject, JSObject>(Context::wasm_js_tag(context.arrow()));
    if tag.deref().base.base.eq(WasmTagObject::tag(js_tag.arrow()).base) {
        Isolate::throw(
            isolate,
            <TaggedArrayBase<FixedArray, Object>>::get(
                values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    } else {
        let exception = WasmExceptionPackage::make_fixed_array(isolate, tag, values, MaybeDirectHandle::<Map>::new());
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }
}

pub unsafe fn runtime_wasm_re_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_re_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_re_throw_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::re_throw(isolate, args.base.index(0))
}

pub unsafe fn runtime_wasm_stack_guard(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_stack_guard_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_stack_guard_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_stack_guard_loop_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_stack_guard_loop_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::NoHeapWrites)
}

pub unsafe fn runtime_wasm_compile_lazy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_compile_lazy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_compile_lazy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let func_index = args.base.smi_value_at(1);
    // Note: This runtime function *must not* cause a GC, because the calling
    // builtin (also called "WasmCompileLazy") spilled all arguments to the call
    // but those are never visited by GC.
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    // A raw pointer is fine here, as the native module is kept alive by the
    // caller implicitly (via the `WasmTrustedInstanceData`).
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow());
    Isolate::set_context(
        isolate,
        <Tagged<Context>>::from_tagged::<NativeContext>(WasmTrustedInstanceData::native_context(
            trusted_instance_data.arrow(),
        )),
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
    Isolate::set_context(
        isolate,
        <Tagged<Context>>::from_tagged::<NativeContext>(WasmTrustedInstanceData::native_context(
            trusted_instance_data.arrow().arrow().arrow(),
        )),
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
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        WasmTrustedInstanceData::feedback_vectors(trusted_instance_data.arrow().arrow().arrow()).arrow()
            as *mut TaggedArrayBase<FixedArray, Object>,
        declared_func_index as u32,
        TaggedObject::from_tagged_impl(vector.deref().base.base),
        DEFAULT_MODE,
    );
    Isolate::set_context(isolate, <Tagged<Context>>::new());
    vector.deref()
}

pub unsafe fn runtime_wasm_allocate_feedback_vector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_feedback_vector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_feedback_vector_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_liftoff_deopt_finish_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_liftoff_deopt_finish_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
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
            if StackFrame::is_wasm(frame)
                && WasmCode::is_liftoff({
                    let object = WasmFrame::cast(frame) as *const WasmFrame;
                    WasmFrame::wasm_code(object)
                })
            {
                let wasm_frame = WasmFrame::cast(frame);
                let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
                    ((**(wasm_frame as *const *const WasmFrameVtable)).trusted_instance_data)(wasm_frame),
                    isolate,
                );
                let vector_address = StackFrame::fp(wasm_frame as *const StackFrame)
                    .wrapping_sub(WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET as usize);
                let feedback_slot_value = TaggedObject::with_o(*memory::<isize>(vector_address) as usize);
                check!(feedback_slot_value.base.is_smi(), c"feedback_slot_value.IsSmi()");
                let declared_func_index = cast::<TaggedObject, TaggedSmi, Smi, Object>(feedback_slot_value).value();
                let mut vector = <TaggedArrayBase<FixedArray, Object>>::get(
                    WasmTrustedInstanceData::feedback_vectors(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    declared_func_index as u32,
                );
                // If the vector doesn't exist, allocate a new feedback vector. This
                // happens if the corresponding function wasn't executed in Liftoff yet
                // for this particular module instantiation.
                if vector.base.eq(Smi::zero().base) {
                    if (*V8_FLAGS.p()).trace_deopt_verbose.to_bool() {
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
                            rt::temp!(t, basic_string<i8>);
                            print_f(
                                c"Wasm deoptimization: allocating feedback vector for function %s [%d]\n".as_ptr(),
                                rt::va!(
                                    if !code.is_null() {
                                        WasmCode::debug_name(t.p(), code);
                                        <basic_string<i8>>::c_str(t.live())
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
            WasmFuncRef::internal(func_ref.arrow(), IsolateForSandbox::new::<Isolate>(isolate)).arrow(),
            &raw mut external_function
        ),
        c"func_ref->internal(isolate)->try_get_external(&external_function)"
    );
    check!(
        SharedFunctionInfo::has_wasm_exported_function_data(
            JSFunction::shared(external_function.arrow()).arrow(),
            IsolateForSandbox::new::<Isolate>(isolate)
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_tier_up_js_to_wasm_wrapper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_tier_up_js_to_wasm_wrapper_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Avoid allocating a HandleScope and handles on the fast path.
    let mut function_data =
        sbx_cast::<TrustedObject, WasmExportedFunctionData, CastTraitsWasmExportedFunctionData>(trusted_cast::<
            TaggedObject,
            Tagged<TrustedObject>,
            TrustedObject,
            Object,
        >(
            args.base.index(0)
        ));
    let mut trusted_data = WasmExportedFunctionData::instance_data(function_data.arrow());
    let module = WasmTrustedInstanceData::module(trusted_data.arrow());
    let function_index = WasmExportedFunctionData::function_index(function_data.arrow());
    let function = VectorWasmFunction::index_const(&raw const (*module).functions, function_index as usize);
    let sig_id = WasmModule::canonical_sig_id(module, (*function).sig_index);
    let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id);
    let mut wrapper_code = WasmExportWrapperCache::get(isolate, sig_id);
    if wrapper_code.base.is_null() {
        // Set the context on the isolate and open a handle scope for allocation of
        // new objects. Wrap {trusted_data} in a handle so it survives GCs.
        Isolate::set_context(
            isolate,
            <Tagged<Context>>::from_tagged::<NativeContext>(WasmTrustedInstanceData::native_context(
                trusted_data.arrow(),
            )),
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let trusted_data_handle = DirectHandle::<WasmTrustedInstanceData>::with_object(trusted_data, isolate);
        let new_wrapper_code = JSToWasmWrapperCompilationUnit::compile_js_to_wasm_wrapper(isolate, sig);
        // Compilation must have installed the wrapper into the cache.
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
        VectorWasmExport::begin_const(&raw const (*module).export_table).__i,
        VectorWasmExport::end_const(&raw const (*module).export_table).__i,
    ) {
        if exp.kind != EXTERNAL_FUNCTION {
            continue;
        }
        let index = exp.index as i32;
        if index == function_index {
            // Already replaced.
            continue;
        }
        let exp_function = VectorWasmFunction::index_const(&raw const (*module).functions, index as usize);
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_is_wasm_external_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_external_function_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), WasmExternalFunction::is_wasm_external_function(args.base.index(0)))
            .base
            .base,
    )
}

pub unsafe fn runtime_tier_up_wasm_to_js_wrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_tier_up_wasm_to_js_wrapper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_tier_up_wasm_to_js_wrapper_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let import_data = DirectHandle::<WasmImportData>::with_object(
        sbx_cast::<TrustedObject, WasmImportData, CastTraitsWasmImportData>(trusted_cast::<
            TaggedObject,
            Tagged<TrustedObject>,
            TrustedObject,
            Object,
        >(args.base.index(0))),
        isolate,
    );
    Isolate::set_context(
        isolate,
        <Tagged<Context>>::from_tagged::<NativeContext>(WasmImportData::native_context(
            import_data.arrow().arrow().arrow(),
        )),
    );
    let sig = WasmImportData::sig(import_data.arrow().arrow().arrow());
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    // Compile a wrapper for the target callable.
    let mut callable = DirectHandle::<JSReceiver>::with_object(
        cast::<TaggedJSReceiver, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Undefined>>(
            WasmImportData::callable(import_data.arrow().arrow().arrow()),
        ),
        isolate,
    );
    let suspend = WasmImportData::suspend(import_data.arrow().arrow().arrow());
    // We don't need to care about exactness of the import here, because that
    // has already been validated (hence no LinkError can happen here).
    let expected_type = CanonicalValueType::ref_(
        CanonicalSig::index(sig),
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        RefTypeKind::Function,
    );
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
    let mut expected_arity =
        Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
    if matches!(kind, ImportCallKind::JSFunction) {
        expected_arity = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
            JSFunction::shared(
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(callable)
                    .arrow()
                    .arrow()
                    .arrow(),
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
    <WasmWrapperCache<ImportWrapperCacheKey>>::publish_counter_updates(
        cache as *mut WasmWrapperCache<ImportWrapperCacheKey>,
        isolate,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_tier_up(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
        let trusted_data = trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
        rt::local!(
            frame_finder = FrameFinder::construct(
                isolate,
                initializer_list::<u32> {
                    __begin: &[StackFrame::EXIT] as *const [StackFrameType; 1] as *const StackFrameType,
                    __size: 1
                }
            )
        );
        let frame = FrameFinder::frame(frame_finder);
        let mut func_index = WasmFrame::get_innermost_function_index(frame);
        if (*V8_FLAGS.p()).wasm_sync_tier_up.to_bool()
            && !(*V8_FLAGS.p()).wasm_generate_compilation_hints.to_bool()
            && !(*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.to_bool()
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
            AtomicBasePerThreadSynchState::store(
                &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_data.arrow())
                    .offset(array_index as isize))
                .base
                .base,
                (*V8_FLAGS.p()).wasm_tiering_budget.to_i32() as u32,
                MEMORY_ORDER_RELAXED,
            );
        } else if (*V8_FLAGS.p()).wasm_generate_compilation_hints.to_bool()
            || (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.to_bool()
        {
            // In this case, we do not tierup functions. However we have to remember
            // that we marked them for tierup.
            let _marked_for_tierup_mutex_guard = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(WasmTrustedInstanceData::module(trusted_data.arrow()) as *mut WasmModule))
                    .compilation_hints_mutex,
            ));
            UnorderedSetU32::emplace_i32(
                &raw mut (*(WasmTrustedInstanceData::module(trusted_data.arrow()) as *mut WasmModule))
                    .marked_for_tierup,
                &raw mut func_index,
            );
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index =
                declared_function_index(WasmTrustedInstanceData::module(trusted_data.arrow()), func_index);
            AtomicBasePerThreadSynchState::store(
                &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_data.arrow())
                    .offset(array_index as isize))
                .base
                .base,
                (*V8_FLAGS.p()).wasm_tiering_budget.to_i32() as u32,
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_i32_atomic_wait_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_i32_atomic_wait_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let memory_index = args.base.smi_value_at(1);
    let offset_double = args.base.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = number_to_int32(args.base.index(3));
    let timeout_ns = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(4));
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = WasmMemoryObject::backing_store(
            WasmTrustedInstanceData::memory_object(trusted_instance_data.arrow(), memory_index).arrow()
        )
    );
    // Should have trapped if address was OOB.
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow(
        &raw mut backing_store,
    ))) || !Isolate::allow_atomics_wait(isolate)
    {
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Atomics.wait".as_ptr(),
                        AllocationType::Young,
                    ),
                )] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            },
        );
    }
    FutexEmulation::wait_wasm32(
        isolate,
        CppGCManagedPtr::<BackingStore>::raw(&raw mut backing_store),
        offset,
        expected_value,
        BigInt::as_int64(timeout_ns.arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn runtime_wasm_i64_atomic_wait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_i64_atomic_wait_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_i64_atomic_wait_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let memory_index = args.base.smi_value_at(1);
    let offset_double = args.base.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(3));
    let timeout_ns = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(4));
    rt::scoped!(
        CppGCManagedPtr<BackingStore>,
        backing_store = WasmMemoryObject::backing_store(
            WasmTrustedInstanceData::memory_object(trusted_instance_data.arrow(), memory_index).arrow()
        )
    );
    // Should have trapped if address was OOB.
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow(
        &raw mut backing_store,
    ))) || !Isolate::allow_atomics_wait(isolate)
    {
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Atomics.wait".as_ptr(),
                        AllocationType::Young,
                    ),
                )] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            },
        );
    }
    FutexEmulation::wait_wasm64(
        isolate,
        CppGCManagedPtr::<BackingStore>::raw(&raw mut backing_store),
        offset,
        BigInt::as_int64(expected_value.arrow(), std::ptr::null_mut::<bool>()),
        BigInt::as_int64(timeout_ns.arrow(), std::ptr::null_mut::<bool>()),
    )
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
    if !(*V8_FLAGS.p()).wasm_skip_null_checks.to_bool()
        && (object.base.eq(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base)
            || waitqueue.base.eq(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base))
    {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapNullDereference,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    if !HeapLayout::in_any_shared_space(object) || !Isolate::allow_atomics_wait(isolate) {
        let op_name: *const i8 =
            if is_wasm_struct_heap_object(object) { c"struct.wait".as_ptr() } else { c"array.wait".as_ptr() };
        return throw_wasm_error(
            isolate,
            MessageTemplate::AtomicsOperationNotAllowed,
            initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        op_name,
                        AllocationType::Young,
                    ),
                )] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            },
        );
    }
    <FutexEmulation as WaitWasmManagedObject<T>>::wait_wasm_managed_object(
        isolate,
        object,
        field_offset,
        cast::<
            TaggedHeapObject,
            Tagged<Managed<FutexManagedObjectWaitList>>,
            Managed<FutexManagedObjectWaitList>,
            HeapObject,
        >(waitqueue),
        expected_value,
        BigInt::as_int64(timeout_ns.arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn runtime_wasm_managed_object_wait32(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait32_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait32_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(args.base.index(0));
    let field_offset = args.base.smi_value_at(1);
    let expected_value: i32 = rt::f64_to_i32(args.base.number_value_at(2));
    let waitqueue = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(args.base.index(3));
    let timeout_ns = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(4));
    wasm_managed_object_wait::<i32>(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_managed_object_wait64(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait64_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait64_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(args.base.index(0));
    let field_offset = args.base.smi_value_at(1);
    let expected_value = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(2));
    let waitqueue = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(args.base.index(3));
    let timeout_ns = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(4));
    wasm_managed_object_wait::<isize>(
        isolate,
        object,
        field_offset,
        BigInt::as_int64(expected_value.arrow(), std::ptr::null_mut::<bool>()),
        waitqueue,
        timeout_ns,
    )
}

pub unsafe fn runtime_wasm_managed_object_wait_ref(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_managed_object_wait_ref_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_managed_object_wait_ref_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(args.base.index(0));
    let field_offset = args.base.smi_value_at(1);
    let expected_value = args.base.index(2);
    let waitqueue = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(args.base.index(3));
    let timeout_ns = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(args.base.index(4));
    wasm_managed_object_wait::<TaggedObject>(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn runtime_wasm_waitqueue_new(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_waitqueue_new_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_waitqueue_new_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Memory fence is implemented in Managed<>::from.
    rt::scoped!(shared_ptr<FutexManagedObjectWaitList>, ptr = make_shared_2::<FutexManagedObjectWaitList>());
    let managed = Managed::<FutexManagedObjectWaitList>::from(
        isolate,
        size_of::<FutexManagedObjectWaitList>(),
        <shared_ptr<FutexManagedObjectWaitList>>::new_copy(ptr),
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
            <Tagged<Context>>::from_tagged::<NativeContext>(WasmTrustedInstanceData::native_context(
                trusted_instance_data.arrow().arrow().arrow(),
            )),
        );
    }
    throw_wasm_error(
        isolate,
        MessageTemplate::WasmTrapTableOutOfBounds,
        initializer_list::<DirectHandle<Object>>::new(),
    )
}

pub unsafe fn runtime_wasm_ref_func(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_ref_func_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_ref_func_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_internal_function_create_external_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_internal_function_create_external_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(14564): Pass WasmFuncRef here instead of WasmInternalFunction.
    let internal = DirectHandle::<WasmInternalFunction>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmInternalFunction>, WasmInternalFunction, Object>(args.base.index(0)),
        isolate,
    );
    TaggedObject::from_tagged_impl(WasmInternalFunction::get_or_create_external(internal).deref().base.base)
}

pub unsafe fn runtime_wasm_function_table_get(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_function_table_get_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_function_table_get_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let table_index = args.base.positive_smi_value_at(1);
    let entry_index = args.base.positive_smi_value_at(2);
    let table = direct_handle_tagged::<Tagged<WasmTableObject>, WasmTableObject>(
        cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                table_index,
            ),
        ),
        isolate,
    );
    // We only use the runtime call for lazily initialized function references.
    if !WasmTableObject::is_in_bounds(table.arrow().arrow().arrow(), entry_index) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapTableOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    WasmTableObject::get(isolate, table, entry_index).deref_object()
}

pub unsafe fn runtime_wasm_function_table_set(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_function_table_set_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_function_table_set_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let table_index = args.base.positive_smi_value_at(1);
    let entry_index = args.base.positive_smi_value_at(2);
    let element = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
    let table = direct_handle_tagged::<Tagged<WasmTableObject>, WasmTableObject>(
        cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                table_index,
            ),
        ),
        isolate,
    );
    // We only use the runtime call for lazily initialized function references.
    if !WasmTableObject::is_in_bounds(table.arrow().arrow().arrow(), entry_index) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapTableOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.arrow(), table_index),
        isolate,
    );
    WasmTableObject::set(isolate, table, dispatch_table, entry_index, element);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_init(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_init_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_init_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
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
        return throw_wasm_error(
            isolate,
            *optional::<MessageTemplate>::value_mut(&raw mut opt_error),
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_table_copy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_copy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_copy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_grow_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let table_index = args.base.positive_smi_value_at(1);
    let value = DirectHandle::<Object>::with_object_object(args.base.index(2), isolate);
    let delta = args.base.positive_smi_value_at(3);
    let table = DirectHandle::<WasmTableObject>::with_object(
        cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                table_index,
            ),
        ),
        isolate,
    );
    let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.arrow(), table_index),
        isolate,
    );
    let result = WasmTableObject::grow(isolate, table, dispatch_table, delta, value);
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

pub unsafe fn runtime_wasm_table_fill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_table_fill_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_table_fill_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let table_index = args.base.positive_smi_value_at(1);
    let start = args.base.positive_smi_value_at(2);
    let value = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
    let count = args.base.positive_smi_value_at(4);
    let table = DirectHandle::<WasmTableObject>::with_object(
        cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                table_index,
            ),
        ),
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
    let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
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
    let script = DirectHandle::<Script>::with_object(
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
        let weak_instance_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(weak_instance_list.arrow()));
        for i in 0..weak_instance_len {
            if WeakArrayList::get(weak_instance_list.arrow(), i).base.is_cleared() {
                continue;
            }
            WasmTrustedInstanceData::set_break_on_entry(
                WasmInstanceObject::trusted_data(
                    cast::<TaggedHeapObject, Tagged<WasmInstanceObject>, WasmInstanceObject, HeapObject>(
                        WeakArrayList::get(weak_instance_list.arrow(), i).base.get_heap_object(),
                    )
                    .arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
                false as u8,
            );
        }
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
            ((**(frame as *const *const WasmFrameVtable)).position)(frame),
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
            DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            step_action,
            break_reasons,
        );
        return true;
    }
    paused_on_instrumentation
}

pub unsafe fn runtime_wasm_debug_break(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_debug_break_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_debug_break_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(
        frame_finder = FrameFinder::construct(
            isolate,
            initializer_list::<u32> {
                __begin: &[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK] as *const [StackFrameType; 2]
                    as *const StackFrameType,
                __size: 2
            }
        )
    );
    let frame = FrameFinder::frame(frame_finder);
    let trusted_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame),
        isolate,
    );
    Isolate::set_context(
        isolate,
        <Tagged<Context>>::from_tagged::<NativeContext>(WasmTrustedInstanceData::native_context(
            trusted_data.arrow().arrow().arrow(),
        )),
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
            Heap::move_range::<CompressedObjectSlot>(
                Isolate::heap(isolate),
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Heap::copy_range::<CompressedObjectSlot>(
                Isolate::heap(isolate),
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_copy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_copy_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let dst_array = cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(0));
    let dst_index = args.base.positive_smi_value_at(1);
    let src_array = cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(2));
    let src_index = args.base.positive_smi_value_at(3);
    let length = args.base.positive_smi_value_at(4);
    wasm_array_copy_impl(isolate, dst_array, dst_index, src_array, src_index, length)
}

pub unsafe fn runtime_wasm_allocate_descriptor_struct(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_descriptor_struct_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_descriptor_struct_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let map =
        DirectHandle::<Map>::with_object(cast::<TaggedObject, Tagged<Map>, Map, Object>(args.base.index(1)), isolate);
    let type_index = ModuleTypeIndex { base: TypeIndex { index: args.base.positive_smi_value_at(2) } };
    let first_field = DirectHandle::<Object>::with_object_object(args.base.index(3), isolate);
    if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_new_segment_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_new_segment_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let is_numeric = args.base.positive_smi_value_at(1) == 0;
    let segment_index = args.base.positive_smi_value_at(2);
    let offset = args.base.positive_smi_value_at(3);
    let length = args.base.positive_smi_value_at(4);
    let rtt =
        DirectHandle::<Map>::with_object(cast::<TaggedObject, Tagged<Map>, Map, Object>(args.base.index(5)), isolate);
    let type_info = Map::wasm_type_info(rtt.arrow().arrow().arrow());
    let element_type = WasmTypeInfo::element_type(type_info.arrow());
    let allocation: AllocationType =
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&WasmTypeInfo::type_(type_info.arrow()).base.is_shared()) {
            AllocationType::SharedOld
        } else {
            AllocationType::Young
        };
    let element_size = element_type.base.value_kind_size() as u32;
    // This check also implies no overflow.
    if length > WasmArray::max_length_u32(element_size) as u32 {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapArrayTooLarge,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    if is_numeric {
        // No chance of overflow due to the check a few lines above.
        let length_in_bytes = length.wrapping_mul(element_size);
        let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::get(
            WasmTrustedInstanceData::data_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
            segment_index,
        );
        if !is_in_bounds_u32(offset, length_in_bytes, segment_source.length()) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapDataSegmentOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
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
        let elem_segment_raw = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            ),
            isolate,
        );
        let module_elem_segment = VectorWasmElemSegment::index_const(
            &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow())).elem_segments,
            segment_index as usize,
        );
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if is_fixed_array(elem_segment_raw.deref_object()) {
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(elem_segment_raw)
                    .arrow()
                    .arrow()
                    .arrow() as *const FixedArrayBase,
            ))
        } else {
            (*module_elem_segment).element_count
        };
        if !is_in_bounds_usize(offset as usize, length as usize, segment_length as usize) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapElementSegmentOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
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
                MessageTemplate::message_template(
                    cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
                ),
                initializer_list::<DirectHandle<Object>>::new(),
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
        if !is_in_bounds_u32(array_index, length, WasmArray::length(array.arrow().arrow().arrow())) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapArrayOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
        }
        // No chance of overflow, due to the check above and the limit in array
        // length.
        let length_in_bytes = length.wrapping_mul(element_type.base.value_kind_size() as u32);
        let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::get(
            WasmTrustedInstanceData::data_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
            segment_index,
        );
        if !is_in_bounds_u32(segment_offset, length_in_bytes, segment_source.length()) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapDataSegmentOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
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
        let elem_segment_raw = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            ),
            isolate,
        );
        let module_elem_segment = VectorWasmElemSegment::index_const(
            &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow())).elem_segments,
            segment_index as usize,
        );
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if is_fixed_array(elem_segment_raw.deref_object()) {
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(elem_segment_raw)
                    .arrow()
                    .arrow()
                    .arrow() as *const FixedArrayBase,
            ))
        } else {
            (*module_elem_segment).element_count
        };
        if !is_in_bounds_usize(segment_offset as usize, length as usize, segment_length as usize) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapElementSegmentOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
        }
        if !is_in_bounds_u32(array_index, length, WasmArray::length(array.arrow().arrow().arrow())) {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapArrayOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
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
            return throw_wasm_error(
                isolate,
                *optional::<MessageTemplate>::value_mut(&raw mut opt_error),
                initializer_list::<DirectHandle<Object>>::new(),
            );
        }
        let elements = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            )),
            isolate,
        );
        if length > 0 {
            Heap::copy_range::<CompressedObjectSlot>(
                Isolate::heap(isolate),
                array.deref().base,
                WasmArray::element_slot(array.arrow().arrow().arrow(), array_index),
                <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_array_init_segment_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_init_segment_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let is_numeric = args.base.positive_smi_value_at(1) == 0;
    let segment_index = args.base.positive_smi_value_at(2);
    let array = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(3)),
        isolate,
    );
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
    rt::scoped!(UniquePtrStackMemory, target_stack = StackPool::get_or_allocate(Isolate::stack_pool(isolate)));
    (*StackMemory::jmpbuf(target_stack.arrow())).parent = std::ptr::null_mut::<StackMemory>();
    (*StackMemory::jmpbuf(target_stack.arrow())).stack_limit = StackMemory::jslimit(target_stack.arrow());
    (*StackMemory::jmpbuf(target_stack.arrow())).sp = StackMemory::base(target_stack.arrow());
    (*StackMemory::jmpbuf(target_stack.arrow())).fp = NULL_ADDRESS;
    (*StackMemory::jmpbuf(target_stack.arrow())).state = StackState::Suspended;
    (*StackMemory::jmpbuf(target_stack.arrow())).is_on_central_stack = false;
    if (*V8_FLAGS.p()).wasm_wasmfx.to_bool() {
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
    VectorStackMemory::emplace_back_13::<*mut UniquePtrStackMemory>(
        Isolate::wasm_stacks(isolate),
        &raw mut target_stack,
    );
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
                        WasmFrame::summarize(
                            t.p(),
                            wasm_frame,
                            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                        );
                        t.live()
                    }));
                }
            } else if StackFrame::is_javascript(frame) {
                // By construction, the first JS frame must be the JSPI entry point and is
                // outside of the captured stack. Stop the count.
                break;
            }
            StackFrameIterator::advance(it);
        }
    }
    count
}

pub unsafe fn runtime_wasm_suspended(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_suspended_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_suspended_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let awaited_promise = DirectHandle::<JSPromise>::with_object(
        cast::<TaggedObject, Tagged<JSPromise>, JSPromise, Object>(args.base.index(0)),
        isolate,
    );
    let suspender = DirectHandle::<WasmSuspenderObject>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmSuspenderObject>, WasmSuspenderObject, Object>(args.base.index(1)),
        isolate,
    );
    let throwaway =
        DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise_without_hook(Isolate::factory(isolate)));
    let skip_frame_count = get_wasm_frame_count(isolate, suspender.deref());
    Isolate::on_async_function_suspended(isolate, throwaway, awaited_promise, skip_frame_count);
    JSPromise::set_has_handler(throwaway.arrow().arrow().arrow(), true);
    if Debug::is_active(Isolate::debug(isolate)) {
        let promise_obj =
            TaggedObject::from_tagged_impl(WasmSuspenderObject::promise(suspender.arrow().arrow().arrow()).base.base);
        if is_js_promise(promise_obj) {
            let outer_promise = DirectHandle::<JSPromise>::with_object(
                cast::<TaggedObject, Tagged<JSPromise>, JSPromise, Object>(promise_obj),
                isolate,
            );
            Object::set_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_promise(throwaway),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::promise_handled_by_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle_js_promise(outer_promise),
                StoreOrigin::MaybeKeyed,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_clear_wasm_suspender_resume_field_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_wasm_suspender_resume_field_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Should only be used in stress stack switching mode.
    check_3!((*V8_FLAGS.p()).stress_wasm_stack_switching, c"v8_flags.stress_wasm_stack_switching");
    let suspender =
        trusted_cast::<TaggedObject, Tagged<WasmSuspenderObject>, WasmSuspenderObject, Object>(args.base.index(0));
    WasmSuspenderObject::set_resume(
        suspender.arrow(),
        TaggedJSObjectOrUndefined::from_tagged_read_only::<Undefined>(
            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
        ),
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
    pub const fn kind(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl PrototypesSetup {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, data: ConstVector<u8>) {
        Decoder::construct(this as *mut Decoder, data, 0);
        (*this).base.vptr = &raw const PROTOTYPES_SETUP_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).method_wrapper = DirectHandle::<SharedFunctionInfo>::new();
        // kLength == 0 may look weird, but it's what you'd get for
        // function wrapper(...args) { return wasm_func(this, ...args); }.
        (*this).method_wrapper =
            DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
                Isolate::factory((*this).isolate),
                MaybeDirectHandle::<String>::new(),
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
                                    Factory::new_type_error_with_args_and_args_internalized_string_null(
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
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        let mut constructor = DirectHandle::<JSFunction>::new();
                        if !Self::next_function(this).to(&raw mut constructor) {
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
                            ConstVector::<u8>::with_data(name_start, name_length as usize),
                            constructors,
                        );
                        if wrapped_constructor.is_null() {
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
                                        Factory::new_range_error_with_args_string(
                                            Isolate::factory(Self::isolate(this)),
                                            MessageTemplate::OutOfMemory,
                                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                                c"too many constructor properties in configureAll".as_ptr(),
                                                AllocationType::Young,
                                            ),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                );
                            }
                            Self::to_dictionary_mode(
                                this,
                                DirectHandle::<JSObject>::from_direct_handle_js_function(wrapped_constructor),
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
                                        DirectHandle::<JSReceiver>::from_direct_handle_js_function(wrapped_constructor),
                                        method,
                                        function,
                                    )
                                {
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
                        Decoder::errorf_u32_u32_u32(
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
                                Factory::new_range_error_with_args_string(
                                    Isolate::factory(Self::isolate(this)),
                                    MessageTemplate::OutOfMemory,
                                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                        c"too many methods in configureAll".as_ptr(),
                                        AllocationType::Young,
                                    ),
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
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
                        if num_methods > 0 && is_js_object_heap_object(prototype.deref().base) {
                            let proto = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
                                prototype,
                            );
                            Self::to_dictionary_mode(this, proto, num_methods as i32);
                            let map = HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject);
                            if Map::instance_type(map.arrow()) == instance_types::JS_OBJECT_TYPE {
                                // JS_OBJECT_TYPE implies no access checks or interceptors.
                                dictionary = direct_handle_tagged::<Tagged<NameDictionary>, NameDictionary>(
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
                        Isolate::throw(
                            Self::isolate(this),
                            TaggedObject::from_tagged_impl(
                                Factory::new_type_error_with_args_and_args_internalized_string_null(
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
                            std::ptr::null_mut::<MessageLocation>(),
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
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        // Wrap the function to pass the JS receiver as first Wasm param.
                        let context = Factory::new_builtin_context(
                            Isolate::factory((*this).isolate),
                            DirectHandle::<NativeContext>::from_handle(Isolate::native_context((*this).isolate)),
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
                            function = DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(
                                JSFunctionBuilder::set_map(
                                    t,
                                    DirectHandle::<Map>::from_handle(Isolate::function_with_readonly_prototype_map(
                                        (*this).isolate,
                                    )),
                                ),
                            ));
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
                                    <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<NameDictionary>(
                                        dictionary.deref(),
                                    ),
                                );
                                if !Self::install_method(this, prototype, method, function) {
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
                                    DirectHandle::<Object>::from_direct_handle_js_function(function),
                                )
                                .to_handle(&raw mut dictionary)
                                {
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
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                                );
                            }
                        }
                        JSReceiver::set_properties(
                            prototype.arrow().arrow().arrow(),
                            <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<NameDictionary>(
                                dictionary.deref(),
                            ),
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
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(Self::isolate(this)),
                                        MessageTemplate::CalledOnNullOrUndefined,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                            c"Object.setPrototypeOf".as_ptr(),
                                            AllocationType::Young,
                                        ),
                                    )
                                    .deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        // Previous entries in the prototypes array may have been overwritten
                        // since we last saw them, so we cannot make any assumptions about them.
                        let parent: DirectHandle<Object> = ((**(this as *const *const PrototypesSetupVtable))
                            .prototype_by_index)(
                            this, parent_idx as u32
                        );
                        if !JSReceiver::set_prototype(
                            Self::isolate(this),
                            prototype,
                            parent,
                            true,
                            ShouldThrow::ThrowOnError,
                        )
                        .from_maybe(&false)
                        {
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
        if ((**(this as *const *const PrototypesSetupVtable)).has_more_functions)(this) {
            Decoder::error_with_msg(this as *mut Decoder, c"unconsumed functions".as_ptr());
        }
        if ((**(this as *const *const PrototypesSetupVtable)).has_more_prototypes)(this) {
            Decoder::error_with_msg(this as *mut Decoder, c"unconsumed prototypes".as_ptr());
        }
        if Decoder::more(this as *const Decoder) {
            Decoder::error_with_msg(this as *mut Decoder, c"unconsumed data".as_ptr());
        }
        if !Decoder::ok(this as *const Decoder) {
            let message = DirectHandle::<String>::from_handle(
                Factory::new_string_from_utf8(
                    Isolate::factory(Self::isolate(this)),
                    <basic_string<i8>>::to_string_view(WasmError::message(Decoder::error(this as *const Decoder))),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
            let error = DirectHandle::<JSObject>::from_handle(Factory::new_error_js_function_string_2(
                Isolate::factory(Self::isolate(this)),
                DirectHandle::<JSFunction>::from_handle(Isolate::wasm_runtime_error_function(Self::isolate(this))),
                message,
                DirectHandle::<Object>::new(),
            ));
            return Isolate::throw(
                Self::isolate(this),
                TaggedObject::from_tagged_impl(error.deref().base.base),
                std::ptr::null_mut::<MessageLocation>(),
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
                name: ConstVector::<u8>::new(),
            };
        }
        let name_length = Decoder::consume_u32v(this as *mut Decoder, c"name length".as_ptr());
        if !Decoder::ok(this as *const Decoder) {
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: ConstVector::<u8>::new(),
            };
        }
        let name_start = Decoder::pc(this as *const Decoder);
        Decoder::consume_bytes(this as *mut Decoder, name_length, c"skip".as_ptr());
        if !Decoder::ok(this as *const Decoder) {
            return PrototypesSetupMethod {
                kind: PrototypesSetupMethodKind::Method,
                is_static: false,
                name: ConstVector::<u8>::new(),
            };
        }
        PrototypesSetupMethod {
            kind: PrototypesSetupMethodKind::kind(kind),
            is_static,
            name: ConstVector::<u8>::with_data(name_start, name_length as usize),
        }
    }

    #[inline]
    pub unsafe fn next_function(this: *mut Self) -> MaybeDirectHandle<JSFunction> {
        let maybe_func: DirectHandle<Object> =
            ((**(this as *const *const PrototypesSetupVtable)).next_function_internal)(this);
        if maybe_func.is_null() {
            throw_wasm_error(
                (*this).isolate,
                MessageTemplate::WasmTrapArrayOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
            return MaybeDirectHandle::new();
        }
        // TODO(jkummerow): Can we tighten the spec to require non-nullable arrays?
        if is_wasm_null(maybe_func.deref_object()) {
            throw_wasm_error(
                (*this).isolate,
                MessageTemplate::WasmTrapNullFunc,
                initializer_list::<DirectHandle<Object>>::new(),
            );
            return MaybeDirectHandle::new();
        }
        let funcref = cast::<DirectHandle<Object>, DirectHandle<WasmFuncRef>, WasmFuncRef, Object>(maybe_func);
        let internal_function = DirectHandle::<WasmInternalFunction>::with_object(
            WasmFuncRef::internal(funcref.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            (*this).isolate,
        );
        MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<JSFunction>,
            DirectHandle<JSFunction>,
            JSFunction,
            JSFunction,
        >(WasmInternalFunction::get_or_create_external(
            internal_function,
        )))
    }

    #[inline]
    pub unsafe fn next_prototype(this: *mut Self, value_was_null: *mut bool) -> MaybeDirectHandle<JSReceiver> {
        let maybe_proto: DirectHandle<Object> =
            ((**(this as *const *const PrototypesSetupVtable)).next_prototype_internal)(this);
        if maybe_proto.is_null() {
            throw_wasm_error(
                (*this).isolate,
                MessageTemplate::WasmTrapArrayOutOfBounds,
                initializer_list::<DirectHandle<Object>>::new(),
            );
            return MaybeDirectHandle::new();
        }
        if is_heap_object(maybe_proto.deref_object()) {
            let heap_proto = cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(maybe_proto);
            if is_js_object_heap_object(heap_proto.deref_heap_object()) {
                let proto = cast::<DirectHandle<HeapObject>, DirectHandle<JSObject>, JSObject, HeapObject>(heap_proto);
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
                    DirectHandle<HeapObject>,
                    DirectHandle<JSReceiver>,
                    JSReceiver,
                    HeapObject,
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
                Factory::new_type_error_with_args_object(
                    Isolate::factory((*this).isolate),
                    MessageTemplate::ProtoObjectOrNull,
                    maybe_proto,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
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
            cast::<DirectHandle<JSObject>, DirectHandle<JSObject>, JSObject, JSObject>(object),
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
            PropertyDescriptor::set_value(
                &raw mut prop,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function(function),
            );
        } else if matches!(method.kind, PrototypesSetupMethodKind::Getter) {
            PropertyDescriptor::set_get(
                &raw mut prop,
                DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_direct_handle_js_function(function),
            );
        } else if matches!(method.kind, PrototypesSetupMethodKind::Setter) {
            PropertyDescriptor::set_set(
                &raw mut prop,
                DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_direct_handle_js_function(function),
            );
        } else {
            // Ruled out by validation.
            unreachable!();
        }
        JSReceiver::define_own_property(
            (*this).isolate,
            receiver,
            DirectHandle::<Object>::from_direct_handle(name),
            &raw mut prop,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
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
                    Factory::new_type_error_with_args_and_args_direct_handle::<String>(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::NonObjectPropertyStoreWithProperty,
                        all_constructors,
                        name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return DirectHandle::new();
        }
        let context = Factory::new_builtin_context(
            Isolate::factory((*this).isolate),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context((*this).isolate)),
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
        let sfi = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
            Isolate::factory((*this).isolate),
            MaybeDirectHandle::<String>::from_direct_handle(name),
            code,
            length as i32,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        SharedFunctionInfo::set_native(sfi.arrow().arrow().arrow(), true);
        SharedFunctionInfo::set_language_mode(sfi.arrow().arrow().arrow(), LanguageMode::Strict);
        let constructor: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct((*this).isolate, sfi, context));
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(
                t,
                DirectHandle::<Map>::from_handle(Isolate::function_with_readonly_prototype_map((*this).isolate)),
            )))
        };
        JSFunction::set_prototype_or_initial_map(
            constructor.arrow().arrow().arrow(),
            <TaggedUnion<UnionMapTheHole>>::from_tagged::<JSReceiver>(prototype.deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut constructor_prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut constructor_prop, false);
        PropertyDescriptor::set_configurable(&raw mut constructor_prop, true);
        PropertyDescriptor::set_writable(&raw mut constructor_prop, true);
        PropertyDescriptor::set_value(
            &raw mut constructor_prop,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function(constructor),
        );
        if !JSReceiver::define_own_property(
            (*this).isolate,
            prototype,
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut constructor_prop,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .from_maybe(&false)
        {
            return DirectHandle::new();
        }
        let mut prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut prop, true);
        PropertyDescriptor::set_configurable(&raw mut prop, true);
        PropertyDescriptor::set_writable(&raw mut prop, true);
        PropertyDescriptor::set_value(
            &raw mut prop,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function(constructor),
        );
        if !JSReceiver::define_own_property(
            (*this).isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(all_constructors),
            DirectHandle::<Object>::from_direct_handle(name),
            &raw mut prop,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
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
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
            DirectHandle<Name>,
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
            Dictionary::<NameDictionary, NameDictionaryShape>::details_at_put::<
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
            Dictionary::<NameDictionary, NameDictionaryShape>::value_at_put::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
                value.deref_object(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::from_direct_handle(property_dictionary);
        }
        if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(
            (*this).isolate,
            property_dictionary,
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .to_handle(&raw mut property_dictionary)
        {
            return MaybeDirectHandle::new();
        }
        LookupIterator::update_protector_isolate(
            (*this).isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<Name>::from_direct_handle(name),
            MaybeDirectHandle::<Object>::from_direct_handle(value),
            MaybeDirectHandle::<Object>::new(),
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
        let pair = DirectHandle::<AccessorPair>::from_handle(FactoryBase::<Factory>::new_accessor_pair(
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
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
            DirectHandle<Name>,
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
                let old_value = Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<
                    { NameDictionary::ENTRY_VALUE_INDEX },
                >(
                    property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    entry,
                );
                if is_accessor_pair(old_value) {
                    let old_pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(old_value);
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
            Dictionary::<NameDictionary, NameDictionaryShape>::details_at_put::<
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
            Dictionary::<NameDictionary, NameDictionaryShape>::value_at_put::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                property_dictionary.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                entry,
                TaggedObject::from_tagged_impl(pair.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::from_direct_handle(property_dictionary);
        }
        if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(
            (*this).isolate,
            property_dictionary,
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .to_handle(&raw mut property_dictionary)
        {
            return MaybeDirectHandle::new();
        }
        LookupIterator::update_protector_isolate(
            (*this).isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<Name>::from_direct_handle(name),
            MaybeDirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            MaybeDirectHandle::<Object>::new(),
        );
        if Name::is_interesting(name.arrow().arrow().arrow() as *mut Name, (*this).isolate) {
            NameDictionary::set_may_have_interesting_properties(property_dictionary.arrow().arrow().arrow(), true);
        }
        MaybeDirectHandle::from_direct_handle(property_dictionary)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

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
    type_info: std::ptr::null(),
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
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        data: ConstVector<u8>,
        prototypes: DirectHandle<WasmArray>,
        functions: DirectHandle<WasmArray>,
    ) {
        PrototypesSetup::construct(this as *mut PrototypesSetup, isolate, data);
        (*this).base.base.vptr = &raw const PROTOTYPES_SETUP_ARRAYS_VTABLE.0.0.slots as *const rt::Table;
        (*this).prototypes = prototypes;
        (*this).functions = functions;
        (*this).prototype_index = 0;
        (*this).function_index = 0;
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
        type_info: std::ptr::null(),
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
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        data: ConstVector<u8>,
        prototypes: DirectHandle<FixedArray>,
        prototypes_start_index: u32,
        prototypes_length: u32,
        functions: DirectHandle<FixedArray>,
        functions_start_index: u32,
        functions_length: u32,
    ) {
        PrototypesSetup::construct(this as *mut PrototypesSetup, isolate, data);
        (*this).base.base.vptr = &raw const PROTOTYPES_SETUP_SECTIONS_VTABLE.0.0.slots as *const rt::Table;
        (*this).prototypes = prototypes;
        (*this).functions = functions;
        (*this).prototype_start_index = prototypes_start_index;
        (*this).prototype_index = prototypes_start_index;
        (*this).prototypes_end = prototypes_start_index.wrapping_add(prototypes_length);
        (*this).function_index = functions_start_index;
        (*this).functions_end = functions_start_index.wrapping_add(functions_length);
    }

    #[inline]
    pub unsafe fn next_function_internal(this: *mut Self) -> DirectHandle<Object> {
        if (*this).function_index >= (*this).functions_end {
            return DirectHandle::new();
        }
        direct_handle_tagged::<TaggedObject, Object>(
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
        direct_handle_tagged::<TaggedObject, Object>(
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
        direct_handle_tagged::<TaggedObject, Object>(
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
        type_info: std::ptr::null(),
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
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(segment_raw),
            isolate,
        );
    }
    let mut opt_error =
        initialize_element_segment(isolate, instance, segment_index, PrecreateExternal::PrecreateExternal);
    if opt_error.base.base.base.base.base.has_value() {
        throw_wasm_error(
            isolate,
            *optional::<MessageTemplate>::value_mut(&raw mut opt_error),
            initializer_list::<DirectHandle<Object>>::new(),
        );
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::<FixedArray>::with_object::<Tagged<FixedArray>>(
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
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
        make_strong_union::<HeapObject, HeapObject, TaggedHeapObject>(cast::<
            TaggedMaybeObject,
            TaggedHeapObjectReference,
            UnionHeapObjectWeakHeapObject,
            UnionHeapObject,
        >(<TaggedArrayBase<
            WeakFixedArray,
            UnionHeapObject,
        >>::get_u32_2(
            Heap::wasm_canonical_rtts(Isolate::heap(isolate)).arrow()
                as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            index,
        )))
        .base,
    )
}

pub unsafe fn runtime_wasm_configure_all_prototypes(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_configure_all_prototypes_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_configure_all_prototypes_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let illegal_cast = MessageTemplate::WasmTrapIllegalCast;
    if !is_wasm_array(args.base.index(0)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::<DirectHandle<Object>>::new());
    }
    if !is_wasm_array(args.base.index(1)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::<DirectHandle<Object>>::new());
    }
    if !is_wasm_array(args.base.index(2)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::<DirectHandle<Object>>::new());
    }
    let prototypes = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(0)),
        isolate,
    );
    let functions = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(1)),
        isolate,
    );
    let data = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(2)),
        isolate,
    );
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
        return throw_wasm_error(isolate, illegal_cast, initializer_list::<DirectHandle<Object>>::new());
    }
    // Arrays on the heap can move on GC, so we create an immovable copy of
    // the data we'll need to decode.
    let length = WasmArray::length(data.arrow().arrow().arrow());
    rt::scoped!(UniqueArray<u8>, immovable_data = <UniqueArray<u8>>::new());
    if length != 0 {
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_with_size::<u8>(
                t.p(),
                WasmArray::element_address(data.arrow().arrow().arrow(), 0) as *const u8,
                length as usize,
            );
            <UniqueArray<u8>>::assign(&raw mut immovable_data, t.live());
        }
    }
    rt::object!(
        decoder = PrototypesSetupArrays::construct(
            isolate,
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const immovable_data)),
            prototypes,
            functions
        )
    );
    PrototypesSetup::setup_prototypes(decoder as *mut PrototypesSetup, constructors)
}

pub unsafe fn runtime_wasm_configure_all_prototypes_opt(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_configure_all_prototypes_opt_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_configure_all_prototypes_opt_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack_buffer = args.base.index(0).base.ptr() as *mut u32;
    let constructors = DirectHandle::<Object>::with_object_object(args.base.index(1), isolate);
    let instance = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(2),
        ),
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
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if !is_in_bounds_usize(
        prototypes_start as usize,
        prototypes_length as usize,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            prototypes_segment.arrow().arrow().arrow() as *const FixedArrayBase,
        )) as usize,
    ) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapElementSegmentOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let mut functions_segment = DirectHandle::<FixedArray>::new();
    if !get_element_segment(isolate, instance, functions_segment_index).to_handle(&raw mut functions_segment) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if !is_in_bounds_usize(
        functions_start as usize,
        functions_length as usize,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            functions_segment.arrow().arrow().arrow() as *const FixedArrayBase,
        )) as usize,
    ) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapElementSegmentOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::get(
        WasmTrustedInstanceData::data_segments(instance.arrow().arrow().arrow()).arrow()
            as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
        data_segment_index,
    );
    if !is_in_bounds_u32(data_start, data_length, segment_source.length()) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapDataSegmentOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let data = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(instance.arrow().arrow().arrow()))
        .sub_vector(
            segment_source.offset().wrapping_add(data_start) as usize,
            segment_source.offset().wrapping_add(data_start).wrapping_add(data_length) as usize,
        );
    rt::object!(
        decoder = PrototypesSetupSections::construct(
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
    PrototypesSetup::setup_prototypes(decoder as *mut PrototypesSetup, constructors)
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_cast_to_special_primitive_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_cast_to_special_primitive_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits = args.base.smi_value_at(1);
    let shared = args.base.smi_value_at(2);
    if args.base.index(0).base.eq(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapNullDereference,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let illegal_cast = MessageTemplate::WasmTrapIllegalCast;
    if !is_wasm_array(args.base.index(0)) {
        return throw_wasm_error(isolate, illegal_cast, initializer_list::<DirectHandle<Object>>::new());
    }
    let obj = cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(0));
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
        return throw_wasm_error(isolate, illegal_cast, initializer_list::<DirectHandle<Object>>::new());
    }
    TaggedObject::from_tagged_impl(obj.base.base)
}

/// Returns the new string if the operation succeeds.  Otherwise throws an
/// exception and returns an empty result.
pub unsafe fn runtime_wasm_string_new_wtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Returns the new string if the operation succeeds.  Otherwise throws an
    // exception and returns an empty result.
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let memory = args.base.positive_smi_value_at(1);
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(2));
    let offset_double = args.base.number_value_at(3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size = number_to_uint32(args.base.index(4));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory);
    if !is_in_bounds_usize(offset, size as usize, mem_size) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapMemOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let bytes = ConstVector::<u8>::with_data(
        WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory).add(offset),
        size as usize,
    );
    let result_string =
        MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8_u8_unicode_config(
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
    if !result_string.to_handle_2::<Object>(&raw mut result) {
        let exception = DirectHandle::<JSObject>::with_object(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable =
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf8_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf8_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(0));
    let array = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(1)),
        isolate,
    );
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
    if !result_string.to_handle_2::<Object>(&raw mut result) {
        let exception = DirectHandle::<JSObject>::with_object(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable =
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf16(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf16_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf16_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let memory = args.base.positive_smi_value_at(1);
    let offset_double = args.base.number_value_at(2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size_in_codeunits = number_to_uint32(args.base.index(3));
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(4));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory);
    if size_in_codeunits > MAX_UINT32 / 2 || !is_in_bounds_usize(offset, (size_in_codeunits * 2) as usize, mem_size) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapMemOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    if (offset & 1) != 0 {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapUnalignedAccess,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let bytes = WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory).add(offset) as *const u8;
    let codeunits = bytes as *const u16;
    let mut result = DirectHandle::<Object>::new();
    if !Factory::new_string_from_two_byte_little_endian(
        Isolate::factory(isolate),
        ConstVector::<u16>::with_data(codeunits, size_in_codeunits as usize),
        config,
    )
    .to_handle_2::<Object>(&raw mut result)
    {
        let exception = DirectHandle::<JSObject>::with_object(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable =
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

pub unsafe fn runtime_wasm_string_new_wtf16_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_wtf16_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_wtf16_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(0)),
        isolate,
    );
    let start = number_to_uint32(args.base.index(1));
    let end = number_to_uint32(args.base.index(2));
    let config = UnicodeConfig::from_u32(args.base.positive_smi_value_at(3));
    let mut result = DirectHandle::<Object>::new();
    if !Factory::new_string_from_utf16(Isolate::factory(isolate), array, start, end, config)
        .to_handle_2::<Object>(&raw mut result)
    {
        let exception = DirectHandle::<JSObject>::with_object(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(Isolate::exception(isolate)),
            isolate,
        );
        let uncatchable =
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(exception),
                uncatchable,
                LookupIteratorConfiguration::OWN
            )
        );
        if !Maybe::<bool>::from_just_mut(&mut JSReceiver::has_property(it)) {
            JSObject::add_property(
                isolate,
                exception,
                uncatchable,
                DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                NONE,
            );
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

pub unsafe fn runtime_wasm_substring(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_substring_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_substring_impl(args: RuntimeArgumentsWithoutHandles, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
    let start = args.base.positive_smi_value_at(1);
    let length = args.base.positive_smi_value_at(2);
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    TaggedObject::from_tagged_impl(
        Factory::new_copied_substring(Isolate::factory(isolate), string, start, length).deref().base.base,
    )
}

pub unsafe fn runtime_wasm_substring_shared(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_substring_shared_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_substring_shared_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_const_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_const_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let index = args.base.positive_smi_value_at(1);
    let literal = VectorWasmStringRefLiteral::index_const(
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_new_segment_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_new_segment_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let segment_index = args.base.positive_smi_value_at(1);
    let offset = args.base.positive_smi_value_at(2);
    let length = args.base.positive_smi_value_at(3);
    let variant = Utf8Variant::utf8_variant(args.base.positive_smi_value_at(4) as u8);
    let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::get(
        WasmTrustedInstanceData::data_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
            as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
        segment_index,
    );
    if !is_in_bounds_u32(offset, length, segment_source.length()) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapDataSegmentOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let source =
        NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()))
            .sub_vector(
                segment_source.offset().wrapping_add(offset) as usize,
                segment_source.offset().wrapping_add(offset).wrapping_add(length) as usize,
            );
    let result = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8_u8(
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
    return_result_or_failure_2!(result, isolate);
}

pub trait MeasureWtf8: Sized {
    unsafe fn measure_wtf8(wtf16: Self) -> u32;
}

/// TODO(12868): Consider unifying with api.cc:String::utf8_length.
pub unsafe fn measure_wtf8_u8(wtf16: ConstVector<u8>) -> u32 {
    let mut previous = Utf16::NO_PREVIOUS_CHARACTER;
    let mut length: u32 = 0;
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
    for i in 0..wtf16.size() {
        let current = *wtf16.index(i) as i32;
        length = length.wrapping_add(Utf8::length(current as u32, previous));
        previous = current;
    }
    length
}

impl MeasureWtf8 for ConstVector<u8> {
    #[inline(always)]
    unsafe fn measure_wtf8(wtf16: Self) -> u32 { measure_wtf8_u8(wtf16) }
}

impl MeasureWtf8 for ConstVector<u16> {
    #[inline(always)]
    unsafe fn measure_wtf8(wtf16: Self) -> u32 { measure_wtf8_u16(wtf16) }
}

pub unsafe fn measure_wtf8_isolate(isolate: *mut Isolate, mut string: DirectHandle<String>) -> u32 {
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
    if FlatContent::is_one_byte(&raw const content) {
        measure_wtf8_u8(FlatContent::to_one_byte_vector(&raw const content))
    } else {
        measure_wtf8_u16(FlatContent::to_uc16_vector(&raw const content))
    }
}

pub trait MaxEncodedSize: Sized {
    unsafe fn max_encoded_size(wtf16: Self) -> usize;
}

pub unsafe fn max_encoded_size(wtf16: ConstVector<u8>) -> usize {
    wtf16.size().wrapping_mul(Utf8::MAX8_BIT_CODE_UNIT_SIZE as usize)
}

impl MaxEncodedSize for ConstVector<u8> {
    #[inline(always)]
    unsafe fn max_encoded_size(wtf16: Self) -> usize { max_encoded_size(wtf16) }
}

pub unsafe fn max_encoded_size_u16(wtf16: ConstVector<u16>) -> usize {
    wtf16.size().wrapping_mul(Utf8::MAX16_BIT_CODE_UNIT_SIZE as usize)
}

impl MaxEncodedSize for ConstVector<u16> {
    #[inline(always)]
    unsafe fn max_encoded_size(wtf16: Self) -> usize { max_encoded_size_u16(wtf16) }
}

pub trait HasUnpairedSurrogate: Sized {
    unsafe fn has_unpaired_surrogate(wtf16: Self) -> bool;
}

pub unsafe fn has_unpaired_surrogate(wtf16: ConstVector<u8>) -> bool { false }

impl HasUnpairedSurrogate for ConstVector<u8> {
    #[inline(always)]
    unsafe fn has_unpaired_surrogate(wtf16: Self) -> bool { has_unpaired_surrogate(wtf16) }
}

pub unsafe fn has_unpaired_surrogate_u16(wtf16: ConstVector<u16>) -> bool {
    Utf16::has_unpaired_surrogate(wtf16.begin(), wtf16.size())
}

impl HasUnpairedSurrogate for ConstVector<u16> {
    #[inline(always)]
    unsafe fn has_unpaired_surrogate(wtf16: Self) -> bool { has_unpaired_surrogate_u16(wtf16) }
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
    result.bytes_written as i32
}

pub unsafe fn encode_wtf8_isolate<GetWritableBytes: Copy>(
    isolate: *mut Isolate,
    variant: Utf8Variant,
    mut string: DirectHandle<String>,
    get_writable_bytes: GetWritableBytes,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> TaggedObject
where
    GetWritableBytes: Call,
{
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let mut message = MessageTemplate::None;
    let written: i32 = {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
        let dst = <GetWritableBytes as Call>::call(&raw const get_writable_bytes, no_gc);
        if FlatContent::is_one_byte(&raw const content) {
            encode_wtf8::<u8>(
                dst,
                offset,
                FlatContent::to_one_byte_vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        } else {
            encode_wtf8::<u16>(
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
        return throw_wasm_error(isolate, message, initializer_list::<DirectHandle<Object>>::new());
    }
    FactoryBase::<Factory>::new_number_from_int(Isolate::factory(isolate) as *mut FactoryBase<Factory>, written)
        .deref_3()
        .base
}

/// Used for storing the name of a string-constants imports module off the heap.
/// Defined here to be able to make use of the helper functions above.
pub unsafe fn to_utf8_lossy(isolate: *mut Isolate, string: DirectHandle<String>, out: *mut basic_string<i8>) {
    let utf8_length = measure_wtf8_isolate(isolate, string);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    <basic_string<i8>>::resize(out, utf8_length as usize);
    let mut content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
    let error_cant_happen: *mut MessageTemplate = std::ptr::null_mut::<MessageTemplate>();
    let oob_cant_happen = MessageTemplate::Invalid;
    if FlatContent::is_one_byte(&raw const content) {
        encode_wtf8::<u8>(
            Vector::<i8>::with_data(<basic_string<i8>>::data_mut(out), <basic_string<i8>>::size(out)),
            0,
            FlatContent::to_one_byte_vector(&raw const content),
            TO_UTF8_LOSSY_VARIANT,
            error_cant_happen,
            oob_cant_happen,
        );
    } else {
        encode_wtf8::<u16>(
            Vector::<i8>::with_data(<basic_string<i8>>::data_mut(out), <basic_string<i8>>::size(out)),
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_measure_utf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_measure_utf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let length: u32 = {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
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
    FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
    )
    .deref_3()
    .base
}

pub unsafe fn runtime_wasm_string_measure_wtf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_measure_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_measure_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
    let length = measure_wtf8_isolate(isolate, string);
    FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
    )
    .deref_3()
    .base
}

pub unsafe fn runtime_wasm_string_encode_wtf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let mut memory = args.base.positive_smi_value_at(1);
    let utf8_variant_value = args.base.positive_smi_value_at(2);
    let string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(3)),
        isolate,
    );
    let offset_double = args.base.number_value_at(4);
    let offset: usize = rt::f64_to_usize(offset_double);
    let utf8_variant = Utf8Variant::utf8_variant(utf8_variant_value as u8);
    let get_writable_bytes = RuntimeWasmStringEncodeWtf8ImplClosure {
        trusted_instance_data: &raw mut trusted_instance_data,
        memory: &raw mut memory,
    };
    encode_wtf8_isolate::<RuntimeWasmStringEncodeWtf8ImplClosure>(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        offset,
        MessageTemplate::WasmTrapMemOutOfBounds,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWasmStringEncodeWtf8ImplClosure {
    pub trusted_instance_data: *mut DirectHandle<WasmTrustedInstanceData>,
    pub memory: *mut u32,
}

impl RuntimeWasmStringEncodeWtf8ImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        Vector::<i8>::with_data(
            WasmTrustedInstanceData::memory_base(
                (*(*this).trusted_instance_data).arrow().arrow().arrow(),
                *(*this).memory,
            ) as *mut i8,
            WasmTrustedInstanceData::memory_size(
                (*(*this).trusted_instance_data).arrow().arrow().arrow(),
                *(*this).memory,
            ),
        )
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8>;
}

impl Call for RuntimeWasmStringEncodeWtf8ImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        RuntimeWasmStringEncodeWtf8ImplClosure::call(this, p1)
    }
}

pub unsafe fn wasm_string_encode_wtf8_array_impl(
    isolate: *mut Isolate,
    utf8_variant_value: u32,
    string: DirectHandle<String>,
    mut array: DirectHandle<WasmArray>,
    start: u32,
) -> TaggedObject {
    let utf8_variant = Utf8Variant::utf8_variant(utf8_variant_value as u8);
    let get_writable_bytes = WasmStringEncodeWtf8ArrayImplClosure { array: &raw mut array };
    encode_wtf8_isolate::<WasmStringEncodeWtf8ArrayImplClosure>(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        start as usize,
        MessageTemplate::WasmTrapArrayOutOfBounds,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf8ArrayImplClosure {
    pub array: *mut DirectHandle<WasmArray>,
}

impl WasmStringEncodeWtf8ArrayImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        Vector::<i8>::with_data(
            WasmArray::element_address((*(*this).array).arrow().arrow().arrow(), 0) as *mut i8,
            WasmArray::length((*(*this).array).arrow().arrow().arrow()) as usize,
        )
    }
}

impl Call for WasmStringEncodeWtf8ArrayImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        WasmStringEncodeWtf8ArrayImplClosure::call(this, p1)
    }
}

pub unsafe fn runtime_wasm_string_encode_wtf8_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf8_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let utf8_variant_value = args.base.positive_smi_value_at(0);
    let string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(1)),
        isolate,
    );
    let array = DirectHandle::<WasmArray>::with_object(
        cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(args.base.index(2)),
        isolate,
    );
    let start = number_to_uint32(args.base.index(3));
    wasm_string_encode_wtf8_array_impl(isolate, utf8_variant_value, string, array, start)
}

pub unsafe fn runtime_wasm_string_to_utf8_array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_to_utf8_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_to_utf8_array_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
    let shared = args.base.smi_value_at(1);
    let mut length = measure_wtf8_isolate(isolate, string);
    let elem_size: i32 = 1;
    if length > WasmArray::max_length_u32(elem_size as u32) as u32 {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapArrayTooLarge,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    rt::local!(initial_value = WasmValue::construct(0));
    let rtts = Heap::wasm_canonical_rtts(Isolate::heap(isolate));
    // This function can only get called from Wasm code, so we can safely assume
    // that the canonical RTT is still around.
    let map = DirectHandle::<Map>::with_object(
        cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                rtts.arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                if shared != 0 {
                    TypeCanonicalizer::PREDEFINED_ARRAY_I8_SHARED_INDEX.base.index
                } else {
                    TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX.base.index
                },
            )
            .base
            .get_heap_object_assume_weak(),
        ),
        isolate,
    );
    let allocation: AllocationType = if shared != 0 { AllocationType::SharedOld } else { AllocationType::Young };
    let mut array = Factory::new_wasm_array(
        Isolate::factory(isolate),
        WASM_I8.to_value_type(),
        length,
        *initial_value,
        map,
        allocation,
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    let get_writable_bytes = RuntimeWasmStringToUtf8ArrayImplClosure { array: &raw mut array, length: &raw mut length };
    encode_wtf8_isolate::<RuntimeWasmStringToUtf8ArrayImplClosure>(
        isolate,
        Utf8Variant::LossyUtf8,
        string,
        get_writable_bytes,
        0,
        MessageTemplate::None,
    );
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWasmStringToUtf8ArrayImplClosure {
    pub array: *mut DirectHandle<WasmArray>,
    pub length: *mut u32,
}

impl RuntimeWasmStringToUtf8ArrayImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        Vector::<i8>::with_data(
            WasmArray::element_address((*(*this).array).arrow().arrow().arrow(), 0) as *mut i8,
            *(*this).length as usize,
        )
    }
}

impl Call for RuntimeWasmStringToUtf8ArrayImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        RuntimeWasmStringToUtf8ArrayImplClosure::call(this, p1)
    }
}

pub unsafe fn runtime_wasm_string_encode_wtf16(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_encode_wtf16_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_encode_wtf16_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let memory = args.base.positive_smi_value_at(1);
    let string = cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(2));
    let offset_double = args.base.number_value_at(3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let start = args.base.positive_smi_value_at(4);
    let length = args.base.positive_smi_value_at(5);
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory);
    const { assert!(String::MAX_LENGTH as usize <= usize::MAX / size_of::<u16>()) };
    if !is_in_bounds_usize(offset, length as usize * size_of::<u16>(), mem_size) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapMemOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    if (offset & 1) != 0 {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapUnalignedAccess,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let dst = WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory).add(offset) as *mut u16;
    String::write_to_flat::<u16>(string, dst, start, length);
    // Unused.
    TaggedObject::from_tagged_impl(Smi::zero().base)
}

pub unsafe fn runtime_wasm_string_as_wtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_as_wtf8_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_as_wtf8_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
    let mut wtf8_length = measure_wtf8_isolate(isolate, string);
    let mut array = DirectHandle::<ByteArray>::from_handle(FactoryBase::<Factory>::new_byte_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        wtf8_length,
        AllocationType::Young,
        AllocationAlignment::TaggedAligned,
    ));
    let utf8_variant = Utf8Variant::Wtf8;
    let get_writable_bytes =
        RuntimeWasmStringAsWtf8ImplClosure { array: &raw mut array, wtf8_length: &raw mut wtf8_length };
    encode_wtf8_isolate::<RuntimeWasmStringAsWtf8ImplClosure>(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        0,
        MessageTemplate::WasmTrapArrayOutOfBounds,
    );
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWasmStringAsWtf8ImplClosure {
    pub array: *mut DirectHandle<ByteArray>,
    pub wtf8_length: *mut u32,
}

impl RuntimeWasmStringAsWtf8ImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        Vector::<i8>::with_data(
            <PrimitiveArrayBase<ByteArray, u8>>::begin(
                (*(*this).array).arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut i8,
            *(*this).wtf8_length as usize,
        )
    }
}

impl Call for RuntimeWasmStringAsWtf8ImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: PerThreadAssertScopeEmpty<false>) -> Vector<i8> {
        RuntimeWasmStringAsWtf8ImplClosure::call(this, p1)
    }
}

pub unsafe fn runtime_wasm_string_view_wtf8_encode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_view_wtf8_encode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_view_wtf8_encode_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        );
    let utf8_variant_value = args.base.positive_smi_value_at(1);
    let array = DirectHandle::<ByteArray>::with_object(
        cast::<TaggedObject, Tagged<ByteArray>, ByteArray, Object>(args.base.index(2)),
        isolate,
    );
    let addr_double = args.base.number_value_at(3);
    let addr: usize = rt::f64_to_usize(addr_double);
    let start = number_to_uint32(args.base.index(4));
    let end = number_to_uint32(args.base.index(5));
    let memory = args.base.positive_smi_value_at(6);
    let utf8_variant = Utf8Variant::utf8_variant(utf8_variant_value as u8);
    let length = end.wrapping_sub(start) as usize;
    if !is_in_bounds_usize(addr, length, WasmTrustedInstanceData::memory_size(trusted_instance_data.arrow(), memory)) {
        return throw_wasm_error(
            isolate,
            MessageTemplate::WasmTrapMemOutOfBounds,
            initializer_list::<DirectHandle<Object>>::new(),
        );
    }
    let memory_start = WasmTrustedInstanceData::memory_base(trusted_instance_data.arrow(), memory);
    let src = <PrimitiveArrayBase<ByteArray, u8>>::begin(
        array.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
    )
    .offset(start as isize) as *const u8;
    let dst = memory_start.add(addr);
    rt::scoped!(VectorElementOfImplCorpusTypeAllocator, surrogates = VectorElementOfImplCorpusTypeAllocator::new());
    if !matches!(utf8_variant, Utf8Variant::Wtf8) {
        Wtf8::scan_for_surrogates(ConstVector::<u8>::with_data(src, length), &raw mut surrogates);
        if matches!(utf8_variant, Utf8Variant::Utf8)
            && !VectorElementOfImplCorpusTypeAllocator::empty(&raw const surrogates)
        {
            return throw_wasm_error(
                isolate,
                MessageTemplate::WasmTrapStringIsolatedSurrogate,
                initializer_list::<DirectHandle<Object>>::new(),
            );
        }
    }
    mem_copy(dst as *mut rt::c_void, src as *const rt::c_void, length);
    for surrogate in rt::values(
        VectorElementOfImplCorpusTypeAllocator::begin(&raw mut surrogates).__i,
        VectorElementOfImplCorpusTypeAllocator::end(&raw mut surrogates).__i,
    ) {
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_view_wtf8_slice_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_view_wtf8_slice_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<ByteArray>::with_object(
        cast::<TaggedObject, Tagged<ByteArray>, ByteArray, Object>(args.base.index(0)),
        isolate,
    );
    let start = number_to_uint32(args.base.index(1));
    let end = number_to_uint32(args.base.index(2));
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_from_code_point_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_from_code_point_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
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
            initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
                    Isolate,
                    { AllocationType::Young as u8 },
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    code_point,
                ))] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            },
        );
    }
    if shared != 0 && code_point <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        let result = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Factory>::new_raw_shared_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
            )
            .to_handle_checked(),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        copy_chars_u32(SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc), &raw const code_point, 1);
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    let mut char_buffer: [u16; 2] = [Utf16::lead_surrogate(code_point), Utf16::trail_surrogate(code_point)];
    let result = DirectHandle::<SeqTwoByteString>::from_handle(
        (if shared != 0 {
            FactoryBase::<Factory>::new_raw_shared_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                rt::len(&raw const char_buffer) as u32,
            )
        } else {
            FactoryBase::<Factory>::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                rt::len(&raw const char_buffer) as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
        })
        .to_handle_checked(),
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    copy_chars_u16_u16(
        SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
        &raw mut char_buffer as *const u16,
        arraysize!(char_buffer),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_wasm_string_hash(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_hash_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_hash_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let string = cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0));
    let hash = Name::ensure_hash(string.arrow() as *mut Name);
    TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base)
}

pub unsafe fn runtime_wasm_string_add_no_map_check_shared(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_string_add_no_map_check_shared_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_string_add_no_map_check_shared_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(0)),
        isolate,
    );
    let right = DirectHandle::<String>::with_object(
        cast::<TaggedObject, Tagged<String>, String, Object>(args.base.index(1)),
        isolate,
    );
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
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_allocate_continuation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_allocate_continuation_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
            args.base.index(0),
        ),
        isolate,
    );
    let func_ref = DirectHandle::<WasmFuncRef>::with_object(
        cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(args.base.index(1)),
        isolate,
    );
    let sig_id = CanonicalTypeIndex { base: TypeIndex { index: args.base.smi_value_at(2) as u32 } };
    rt::scoped!(UniquePtrStackMemory, stack = StackPool::get_or_allocate(Isolate::stack_pool(isolate)));
    let stack_obj = Factory::new_wasm_stack_object(Isolate::factory(isolate), stack.get());
    let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id);
    let pair { first: arg_buffer_size, second: alignment } = get_buffer_size_and_alignment_for::<CanonicalValueType>(
        Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>),
    );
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
    (*StackMemory::jmpbuf(stack.arrow())).parent = std::ptr::null_mut::<StackMemory>();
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
    StackMemory::set_param_types(
        stack.arrow(),
        Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>),
    );
    StackMemory::set_signature_id(stack.arrow(), CanonicalSig::index(sig));
    let cont = Factory::new_wasm_continuation_object(Isolate::factory(isolate), stack_obj);
    // Set the references after the heap allocation, so that they are not
    // immediately stale from a potential GC.
    StackMemory::set_func_ref(stack.arrow(), func_ref.deref());
    StackMemory::set_current_continuation(stack.arrow(), cont.deref());
    StackMemory::set_stack_obj(stack.arrow(), stack_obj.deref());
    VectorStackMemory::emplace_back_13::<*mut UniquePtrStackMemory>(Isolate::wasm_stacks(isolate), &raw mut stack);
    TaggedObject::from_tagged_impl(cont.deref().base.base)
}

pub unsafe fn runtime_wasm_type_assertion_failed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    runtime_wasm_type_assertion_failed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_type_assertion_failed_impl(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> TaggedObject {
    // The "FuzzerSecurityIssueHigh" is needed to label crashes of this as
    // security issues in ClusterFuzz.
    fatal!(c"[FuzzerSecurityIssueHigh] Wasm type assertion violation")
}
