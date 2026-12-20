// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-wasm.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__atomic_base_u32_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::{
    make_shared_FutexManagedObjectWaitList_0, shared_ptr_FutexManagedObjectWaitList, shared_ptr_WasmWrapperHandle,
};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::src::base::bounds::{IsInBounds_u32, IsInBounds_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundDown_usize;
use crate::src::base::memory::{Memory_isize, Memory_usize};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize, SharedFlag};
use crate::src::base::unique_array::{UniqueArray_u8, UniqueCopyOf_u8};
use crate::src::base::vector::{VectorOf_DirectHandle_Object, Vector_const_u16, Vector_const_u8, Vector_i8};
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::data_view_ops::ToString;
use crate::src::codegen::signature::Signature_CanonicalValueType;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, allocation_type, kDontAdapt, kMaxUInt32, kReleaseStore, kSystemPointerSize,
    kTaggedAligned, kThrowOnError, language_mode, store_origin,
};
use crate::src::common::message_template::{MessageTemplate, MessageTemplateFromInt, message_template};
use crate::src::copies::lib::__optional::optional::optional_MessageTemplate;
use crate::src::copies::lib::__utility::pair::{get_0_i32_i32, get_1_i32_i32};
use crate::src::copies::lib::__vector::vector::{
    vector_WasmElemSegment, vector_WasmExport, vector_WasmFunction, vector_WasmStringRefLiteral,
    vector_unique_ptr_StackMemory,
};
use crate::src::copies::lib::initializer_list::{initializer_list_DirectHandle_Object, std__initializer_list_Type_dbb81};
use crate::src::copies::lib::unordered_set::unordered_set_u32;
use crate::src::debug::debug::{Debug, DebugScope};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frames::{
    FrameSummaries, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameIterator_FirstStackOnly,
    StackFrame_Type, WasmFrame, WasmFrame_vtable,
};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexManagedObjectWaitList};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessorPair, DirectHandle_ByteArray, DirectHandle_FixedArray, DirectHandle_JSAny,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPromise, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_Name, DirectHandle_NameDictionary, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_Script, DirectHandle_SeqTwoByteString, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    DirectHandle_WasmArray, DirectHandle_WasmDispatchTable, DirectHandle_WasmExceptionTag, DirectHandle_WasmFuncRef,
    DirectHandle_WasmImportData, DirectHandle_WasmInternalFunction, DirectHandle_WasmMemoryObject,
    DirectHandle_WasmSuspenderObject, DirectHandle_WasmTableObject, DirectHandle_WasmTrustedInstanceData,
    DirectHandle_e0a8, HandleScope, direct_handle_FixedArray, direct_handle_NameDictionary, direct_handle_Object,
    direct_handle_WasmTableObject,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_FixedArray, MaybeDirectHandle_JSFunction, MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map,
    MaybeDirectHandle_NameDictionary, MaybeDirectHandle_Object, MaybeDirectHandle_String_,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::logging::counters::DelayedCounterUpdates;
use crate::src::numbers::conversions::{NumberToInt32, NumberToUint32};
use crate::src::objects::backing_store::{BackingStore, grow_mode};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_08a9, Cast_3548, Cast_925b, Cast_AccessorPair_Object_Tagged, Cast_BigInt_Object_Tagged,
    Cast_ByteArray_Object_Tagged, Cast_FixedArray_Object_DirectHandle, Cast_FixedArray_Object_Tagged,
    Cast_HeapObject_Object_DirectHandle, Cast_HeapObject_Object_Tagged, Cast_JSFunction_af38, Cast_JSFunction_d281,
    Cast_JSObject_HeapObject_DirectHandle, Cast_JSObject_JSObject_DirectHandle, Cast_JSObject_JSReceiver_DirectHandle,
    Cast_JSObject_Object_Tagged, Cast_JSPromise_Object_Tagged, Cast_JSReceiver_0816, Cast_JSReceiver_1f51,
    Cast_JSReceiver_Object_DirectHandle, Cast_Map_HeapObject_Tagged, Cast_Map_Object_Tagged, Cast_Smi_Object_Tagged,
    Cast_String__Object_Tagged, Cast_WasmArray_Object_Tagged, Cast_WasmExceptionTag_Object_Tagged,
    Cast_WasmFuncRef_Object_DirectHandle, Cast_WasmFuncRef_Object_Tagged, Cast_WasmTableObject_Object_Tagged,
    Cast_WasmTagObject_JSObject_Tagged, SbxCast_03dc, SbxCast_WasmImportData_c8ad, TrustedCast_66ff, TrustedCast_94da,
    TrustedCast_TrustedObject_Object_Tagged, TrustedCast_eb33,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6, NameDictionary,
};
use crate::src::objects::fixed_array::{
    TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, WeakArrayList,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::hash_table::{HashTableBase, HashTable_NameDictionary_bcd9};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsFixedArray, IsJSGlobalProxy_Tagged_HeapObject, IsJSObject_Tagged_HeapObject,
    IsJSPromise, IsJSReceiver, IsJSReceiver_Tagged_HeapObject, IsWasmArray, IsWasmStruct_Tagged_HeapObject,
};
use crate::src::objects::instance_type::JS_OBJECT_TYPE;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{CppGCManaged_BackingStore_Ptr, Managed_FutexManagedObjectWaitList};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{KEEP_INOBJECT_PROPERTIES, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{
    IsExceptionHole, IsNull, IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject, IsWasmNull,
};
use crate::src::objects::pod_array::PodArrayBase_WireBytesRef_TrustedByteArray;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{DONT_ENUM, NONE, PropertyDetails, property_cell_type, property_kind};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String_, String__FlatContent};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    MakeStrong_HeapObjectReference, Tagged_3308, Tagged_5e7b, Tagged_BigInt, Tagged_Code, Tagged_Context,
    Tagged_FixedArray, Tagged_HeapObject, Tagged_JSFunction, Tagged_JSObjectOrUndefined, Tagged_Object, Tagged_Smi,
    Tagged_WasmArray, Tagged_WasmExportedFunctionData, Tagged_WasmFuncRef, Tagged_WasmSuspenderObject,
    Tagged_WasmTrustedInstanceData,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::{UnicodeConfig, Utf16, Utf8, Utf8Variant, Wtf8, utf8_variant};
use crate::src::utils::memcopy::{CopyChars_u16_u16, CopyChars_u32_u16, MemCopy, MemMove};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::decoder::{Decoder, Decoder_NoName};
use crate::src::wasm::function_compiler::JSToWasmWrapperCompilationUnit;
use crate::src::wasm::module_compiler::{CompileLazy, TierUpNowForTesting, TriggerTierUp};
use crate::src::wasm::module_instantiate::{
    InitializeElementSegment, ResolvedWasmImport, import_call_kind, kOnlyInternalFunction, kPrecreateExternal,
};
use crate::src::wasm::stacks::{GetBufferSizeAndAlignmentFor_CanonicalValueType, JumpBuffer, StackMemory, StackPool};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, TypeIndex, kWasmI8, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::kExternalFunction;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{GetWasmImportWrapperCache, GetWasmStackEntryWrapperCache};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::{kMaxConfigureAllMethods, kMaxConfigureAllStaticProperties};
use crate::src::wasm::wasm_module::{
    JumpTableOffset, NumFeedbackSlots, WasmFunction, WasmModule, WasmStringRefLiteral, declared_function_index,
};
use crate::src::wasm::wasm_objects::{
    JSToWasmObject, WasmArray, WasmCustomMap, WasmExceptionPackage, WasmExportedFunctionData, WasmExternalFunction,
    WasmFuncRef, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject,
    WasmScript, WasmStruct, WasmSuspenderObject, WasmTableObject, WasmTagObject, WasmToJSObject,
    WasmTrustedInstanceData, WasmTypeInfo, kConstructorFunctionContextLength, kConstructorFunctionContextSlot,
    kKeepSharedStrings, kMethodWrapperContextLength, kMethodWrapperContextSlot, kUnshareStrings,
};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kAtomicPrefix, kExprArrayWait, kExprCallFunction, kExprCallRef, kExprRefAsNonNull, kExprReturnCall,
    kExprReturnCallRef, kGCPrefix,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::wasm::wasm_tier::execution_tier;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey, WasmWrapperCache_StackEntryWrapperCacheKey, WasmWrapperHandle,
};
use crate::src::wasm::well_known_imports::well_known_import;

// TODO(13036): See if we can find a way to have the stack walker visit
// tagged values being passed from Wasm to runtime functions. In the meantime,
// disallow access to safe-looking-but-actually-unsafe stack-backed handles
// and thereby force manual creation of safe handles (backed by HandleScope).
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameFinder_WasmFrame {
    pub frame_iterator_: StackFrameIterator,
}

impl FrameFinder_WasmFrame {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, skipped_frame_types: std__initializer_list_Type_dbb81) {
        StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr_FirstStackOnly(
            &raw mut (*this).frame_iterator_,
            isolate,
            Isolate::thread_local_top(isolate),
            StackFrameIterator_FirstStackOnly { _empty: 0 },
        );
        for type_ in rt::values(skipped_frame_types.begin(), skipped_frame_types.end()) {
            StackFrameIterator::Advance(&raw mut (*this).frame_iterator_);
        }
    }

    #[inline]
    pub unsafe fn frame(this: *mut Self) -> *mut WasmFrame {
        WasmFrame::cast(StackFrameIterator::frame(&raw const (*this).frame_iterator_))
    }
}

pub unsafe fn ThrowWasmError(
    isolate: *mut Isolate,
    message: MessageTemplate,
    args: initializer_list_DirectHandle_Object,
) -> Tagged_Object {
    let error_obj = DirectHandle_JSObject::new_JSObject(Factory::NewWasmRuntimeError_Vector_const_DirectHandle_Object(
        Isolate::factory(isolate),
        message,
        VectorOf_DirectHandle_Object(args),
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        error_obj,
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        NONE,
    );
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(error_obj.op_deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_WasmWasmToJSObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmWasmToJSObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmWasmToJSObject(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 0),
        isolate,
    );
    WasmToJSObject(isolate, value, kUnshareStrings).op_deref()
}

pub unsafe fn Runtime_WasmExternConvertAny(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmExternConvertAny(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmExternConvertAny(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 0),
        isolate,
    );
    WasmToJSObject(isolate, value, kKeepSharedStrings).op_deref()
}

pub unsafe fn Runtime_WasmJSToWasmObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmJSToWasmObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmJSToWasmObject(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 0),
        isolate,
    );
    // Make sure ValueType fits properly in a Smi.
    let raw_type = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let expected = CanonicalValueType::FromRawBitField(raw_type as u32);
    let mut error_message = std::ptr::null::<i8>();
    let mut result = DirectHandle_Object::new();
    let success: bool =
        JSToWasmObject(isolate, value, expected, &raw mut error_message).ToHandle_Object(&raw mut result);
    let ret_: Tagged_Object = if success {
        result.op_deref()
    } else {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kWasmTrapJSTypeError)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    };
    ret_
}

pub unsafe fn Runtime_WasmMemoryGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmMemoryGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmMemoryGrow(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    // {memory_index} and {delta_pages} are checked to be positive Smis in the
    // WasmMemoryGrow builtin which calls this runtime function.
    let memory_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let delta_pages = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let memory_object = DirectHandle_WasmMemoryObject::new_Tagged_WasmMemoryObject(
        WasmTrustedInstanceData::memory_object(trusted_instance_data.op_arrow(), memory_index as i32),
        isolate,
    );
    let ret_ = WasmMemoryObject::Grow(isolate, memory_object, delta_pages, grow_mode::kGrowBy);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(ret_).base)
}

// Determines the trap message for trap handler traps by decoding the
// instruction at the faulting bytecode position when MessageTemplate::kNone is
// passed.
pub unsafe fn DetermineTrapHandlerMessage(isolate: *mut Isolate) -> MessageTemplate {
    let mut frame_finder = rt::room!(FrameFinder_WasmFrame);
    FrameFinder_WasmFrame::ctor(
        &raw mut frame_finder,
        isolate,
        std__initializer_list_Type_dbb81 {
            __begin_: &[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK] as *const [StackFrame_Type; 2]
                as *const StackFrame_Type,
            __size_: 2,
        },
    );
    let frame = FrameFinder_WasmFrame::frame(&raw mut frame_finder);
    let pos: i32 = ((**(frame as *const *const WasmFrame_vtable)).position)(frame);
    let mut code_ref_scope = rt::room!(WasmCodeRefScope);
    WasmCodeRefScope::ctor(&raw mut code_ref_scope);
    let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
    let wire_bytes = NativeModule::wire_bytes(WasmCode::native_module(WasmFrame::wasm_code(frame)));
    let mut op = *wire_bytes.at(pos as usize) as WasmOpcode;
    let mut message: MessageTemplate = message_template::kWasmTrapMemOutOfBounds;
    if op as i32 == kGCPrefix as i32
        || op as i32 == kExprRefAsNonNull as i32
        || op as i32 == kExprCallRef as i32
        || op as i32 == kExprReturnCallRef as i32
        || op as i32 == kExprCallFunction as i32
        || op as i32 == kExprReturnCall as i32
    {
        message = message_template::kWasmTrapNullDereference;
    } else if op as i32 == kAtomicPrefix as i32 {
        {
            rt::temp!(t_1, Decoder);
            Decoder::ctor(t_1.p(), wire_bytes, 0);
            op = Decoder::read_prefixed_opcode_NoValidationTag(
                t_1.live(),
                wire_bytes.begin().offset(pos as isize),
                Decoder_NoName::new(c"prefixed opcode".as_ptr()),
            )
            .first;
        }
        // shared-everything atomic instructions.
        if op as i32 >= 0xFE4F || op as i32 == kExprArrayWait as i32 {
            message = message_template::kWasmTrapNullDereference;
        }
    }
    message
}

pub unsafe fn Runtime_ThrowWasmError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_ThrowWasmError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowWasmError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::check!(Isolate::IsOnCentralStack(isolate), V8_Fatal, c"isolate->IsOnCentralStack()");
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut message = MessageTemplateFromInt(RuntimeArguments::smi_value_at(&raw const args.base, 0));
    if message == message_template::kNone {
        message = DetermineTrapHandlerMessage(isolate);
    }
    ThrowWasmError(isolate, message, initializer_list_DirectHandle_Object::new())
}

pub unsafe fn Runtime_ThrowWasmStackOverflow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_ThrowWasmStackOverflow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowWasmStackOverflow(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::StackOverflow(isolate)
}

pub unsafe fn Runtime_WasmThrowJSTypeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmThrowJSTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmThrowJSTypeError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kWasmTrapJSTypeError)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowWasmJSPISuspendError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_ThrowWasmJSPISuspendError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowWasmJSPISuspendError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut message: MessageTemplate = message_template::kWasmSuspendJSFrames;
    let suspender = IsolateData::active_suspender(Isolate::isolate_data(isolate));
    if IsUndefined_Tagged_HeapObject(WasmSuspenderObject::resume(suspender.op_arrow()).base) {
        // We are not within a valid "WebAssembly.promising" scope. This is either a
        // suspender created for a non-promising export call under the stress mode,
        // or the sentinel suspender representing the initial stack.
        // Throw with a more precise error message.
        message = message_template::kWasmSuspendError;
    }
    let error_obj =
        DirectHandle_JSObject::new_JSObject(Factory::NewWasmSuspendError(Isolate::factory(isolate), message));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(error_obj.op_deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowWasmFXSuspendError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_ThrowWasmFXSuspendError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowWasmFXSuspendError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message: MessageTemplate = message_template::kWasmFXSuspendError;
    let error_obj =
        DirectHandle_JSObject::new_JSObject(Factory::NewWasmSuspendError(Isolate::factory(isolate), message));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(error_obj.op_deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_WasmThrowRangeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmThrowRangeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmThrowRangeError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = MessageTemplateFromInt(RuntimeArguments::smi_value_at(&raw const args.base, 0));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError(Isolate::factory(isolate__), message_id).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_WasmThrowDataViewTypeError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmThrowDataViewTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmThrowDataViewTypeError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = MessageTemplateFromInt(RuntimeArguments::smi_value_at(&raw const args.base, 0));
    let op = Isolate::error_message_param(isolate);
    let op_name = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ToString(op),
        allocation_type::kYoung,
    ));
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 1),
        isolate,
    );
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_30a7(Isolate::factory(isolate__), message_id, op_name, value).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_WasmThrowDataViewDetachedError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmThrowDataViewDetachedError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmThrowDataViewDetachedError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = MessageTemplateFromInt(RuntimeArguments::smi_value_at(&raw const args.base, 0));
    let op = Isolate::error_message_param(isolate);
    let op_name = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ToString(op),
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_DirectHandle_String_(Isolate::factory(isolate__), message_id, op_name)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_WasmThrowTypeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmThrowTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmThrowTypeError(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id = MessageTemplateFromInt(RuntimeArguments::smi_value_at(&raw const args.base, 0));
    let arg = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 1),
        isolate,
    );
    if IsSmi_Tagged_Object(arg.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_id).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    } else {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(Isolate::factory(isolate___2), message_id, arg)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }
}

pub unsafe fn Runtime_WasmThrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmThrow(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 2), SourceLocation::CurrentIfDebug());
    let context =
        Tagged_Context::new_NativeContext(WasmTrustedInstanceData::native_context(trusted_instance_data.op_arrow()));
    Isolate::set_context(isolate, context);
    let tag = DirectHandle_WasmExceptionTag::new(
        Cast_WasmExceptionTag_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let values = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
        Cast_FixedArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let js_tag =
        Cast_WasmTagObject_JSObject_Tagged(Context::wasm_js_tag(context.op_arrow()), SourceLocation::CurrentIfDebug());
    if tag.op_deref().base.base.op_eq_1_usize(WasmTagObject::tag(js_tag.op_arrow()).base) {
        Isolate::Throw(
            isolate,
            TaggedArrayBase_FixedArray_Object::get(
                values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    } else {
        let exception =
            WasmExceptionPackage::New_DirectHandle_FixedArray(isolate, tag, values, MaybeDirectHandle_Map::new());
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(exception.op_deref().base.base),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }
}

pub unsafe fn Runtime_WasmReThrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmReThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmReThrow(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::ReThrow(isolate, RuntimeArguments::op_index(&raw const args.base, 0))
}

pub unsafe fn Runtime_WasmStackGuard(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStackGuard(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStackGuard(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let gap = RuntimeArguments::positive_smi_value_at(&raw const args.base, 0);
    // Check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::WasmHasOverflowed(&raw const check, gap as usize) {
        return Isolate::StackOverflow(isolate);
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect)
}

pub unsafe fn Runtime_WasmStackGuardLoop(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStackGuardLoop(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStackGuardLoop(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kNoHeapWrites)
}

pub unsafe fn Runtime_WasmCompileLazy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmCompileLazy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmCompileLazy(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let func_index = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    // Note: This runtime function *must not* cause a GC, because the calling
    // builtin (also called "WasmCompileLazy") spilled all arguments to the call
    // but those are never visited by GC.
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    // A raw pointer is fine here, as the native module is kept alive by the
    // caller implicitly (via the `WasmTrustedInstanceData`).
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow());
    Isolate::set_context(
        isolate,
        Tagged_Context::new_NativeContext(WasmTrustedInstanceData::native_context(trusted_instance_data.op_arrow())),
    );
    CompileLazy(isolate, native_module, func_index);
    DelayedCounterUpdates::Publish(NativeModule::counter_updates(native_module), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(JumpTableOffset(NativeModule::module(native_module), func_index)).base,
    )
}

pub unsafe fn AllocateFeedbackVector(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    declared_func_index: i32,
) -> Tagged_FixedArray {
    Isolate::set_context(
        isolate,
        Tagged_Context::new_NativeContext(WasmTrustedInstanceData::native_context(
            trusted_instance_data.op_arrow().op_arrow().op_arrow(),
        )),
    );
    let module = NativeModule::module(WasmTrustedInstanceData::native_module(
        trusted_instance_data.op_arrow().op_arrow().op_arrow(),
    ));
    let func_index = (declared_func_index as u32).wrapping_add((*module).num_imported_functions) as i32;
    let num_slots = NumFeedbackSlots(module, func_index);
    let vector = FactoryBase_Factory::NewFixedArrayWithZeroes(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        num_slots as u32,
        allocation_type::kYoung,
    );
    TaggedArrayBase_FixedArray_Object::set(
        WasmTrustedInstanceData::feedback_vectors(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *mut TaggedArrayBase_FixedArray_Object,
        declared_func_index as u32,
        Tagged_Object::new_TaggedImpl_1_usize(vector.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    Isolate::set_context(isolate, Tagged_Context::new());
    vector.op_deref()
}

pub unsafe fn Runtime_WasmAllocateFeedbackVector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmAllocateFeedbackVector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmAllocateFeedbackVector(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let declared_func_index = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let native_module_stack_slot =
        RuntimeArguments::address_of_arg_at(&raw const args.base, 2) as *mut *mut NativeModule;
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow().op_arrow().op_arrow());
    // We have to save the native_module on the stack, in case the allocation
    // triggers a GC and we need the module to scan LiftoffSetupFrame stack frame.
    *native_module_stack_slot = native_module;
    Tagged_Object::new_TaggedImpl_1_usize(
        AllocateFeedbackVector(isolate, trusted_instance_data, declared_func_index).base.base,
    )
}

pub unsafe fn Runtime_WasmLiftoffDeoptFinish(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmLiftoffDeoptFinish(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmLiftoffDeoptFinish(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Destroy the Deoptimizer object stored on the isolate.
    let deopt_frame_count = Deoptimizer::DeleteForWasm(isolate);
    let mut i: usize = 0;
    // For each liftoff frame, replace the smi in the feedback vector slot holding
    // the declared function index with the actual feedback vector from the
    // WasmTrustedInstanceData. If it doesn't exist yet, it needs to be allocated
    // (which is also the reason why this wasn't done by the deoptimizer already.)
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            if StackFrame::is_wasm(frame)
                && WasmCode::is_liftoff({
                    let this_1 = WasmFrame::cast(frame) as *const WasmFrame;
                    WasmFrame::wasm_code(this_1)
                })
            {
                let wasm_frame = WasmFrame::cast(frame);
                let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
                    ((**(wasm_frame as *const *const WasmFrame_vtable)).trusted_instance_data)(wasm_frame),
                    isolate,
                );
                let vector_address: usize = StackFrame::fp(wasm_frame as *const StackFrame)
                    .wrapping_sub(WasmLiftoffFrameConstants::kFeedbackVectorOffset as usize);
                let feedback_slot_value = Tagged_Object::new_usize(*Memory_isize(vector_address) as usize);
                rt::check!(feedback_slot_value.base.IsSmi(), V8_Fatal, c"feedback_slot_value.IsSmi()");
                let declared_func_index: i32 =
                    Cast_Smi_Object_Tagged(feedback_slot_value, SourceLocation::CurrentIfDebug()).value();
                let mut vector = TaggedArrayBase_FixedArray_Object::get(
                    WasmTrustedInstanceData::feedback_vectors(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    declared_func_index as u32,
                );
                // If the vector doesn't exist, allocate a new feedback vector. This
                // happens if the corresponding function wasn't executed in Liftoff yet
                // for this particular module instantiation.
                if vector.base.op_eq_1_usize(Smi::zero().base) {
                    if (*v8_flags.p()).trace_deopt_verbose.to_bool() {
                        let mut code_ref_scope = rt::room!(WasmCodeRefScope);
                        WasmCodeRefScope::ctor(&raw mut code_ref_scope);
                        let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
                        let module_func_index =
                            NativeModule::num_imported_functions(WasmTrustedInstanceData::native_module(
                                trusted_instance_data.op_arrow().op_arrow().op_arrow(),
                            ))
                            .wrapping_add(declared_func_index as u32) as i32;
                        let code = NativeModule::GetCode(
                            WasmTrustedInstanceData::native_module(
                                trusted_instance_data.op_arrow().op_arrow().op_arrow(),
                            ),
                            module_func_index as u32,
                        ) as *const WasmCode;
                        {
                            rt::temp!(t_2, string);
                            PrintF(
                                c"Wasm deoptimization: allocating feedback vector for function %s [%d]\n".as_ptr(),
                                rt::va!(
                                    if !code.is_null() {
                                        WasmCode::DebugName(t_2.p(), code);
                                        string::c_str(t_2.live())
                                    } else {
                                        c"<no code object>".as_ptr()
                                    },
                                    module_func_index
                                ),
                            );
                        }
                    }
                    Tagged_Object::op_assign(
                        &raw mut vector,
                        AllocateFeedbackVector(isolate, trusted_instance_data, declared_func_index).base.base,
                    );
                }
                rt::memcpy_inline(
                    vector_address as *mut rt::c_void,
                    &raw mut vector as *const rt::c_void,
                    size_of::<isize>(),
                );
                i = i.wrapping_add(1);
                if i == deopt_frame_count {
                    break;
                }
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ReplaceJSToWasmWrapper(
    isolate: *mut Isolate,
    trusted_instance_data: Tagged_WasmTrustedInstanceData,
    function_index: i32,
    wrapper_code: Tagged_Code,
) {
    let mut func_ref = Tagged_WasmFuncRef::new();
    rt::check!(
        WasmTrustedInstanceData::try_get_func_ref(trusted_instance_data.op_arrow(), function_index, &raw mut func_ref),
        V8_Fatal,
        c"trusted_instance_data->try_get_func_ref(function_index, &func_ref)"
    );
    let mut external_function = Tagged_JSFunction::new();
    rt::check!(
        WasmInternalFunction::try_get_external(
            WasmFuncRef::internal(func_ref.op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
            &raw mut external_function
        ),
        V8_Fatal,
        c"func_ref->internal(isolate)->try_get_external(&external_function)"
    );
    rt::check!(
        SharedFunctionInfo::HasWasmExportedFunctionData(
            JSFunction::shared(external_function.op_arrow()).op_arrow(),
            IsolateForSandbox::new_Isolate(isolate)
        ),
        V8_Fatal,
        c"external_function->shared()->HasWasmExportedFunctionData(isolate)"
    );
    JSFunction::UpdateCode(external_function.op_arrow(), isolate, wrapper_code, UPDATE_WRITE_BARRIER);
}

pub unsafe fn Runtime_TierUpJSToWasmWrapper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_TierUpJSToWasmWrapper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TierUpJSToWasmWrapper(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // Avoid allocating a HandleScope and handles on the fast path.
    let mut function_data = SbxCast_03dc(
        TrustedCast_TrustedObject_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut trusted_data = WasmExportedFunctionData::instance_data(function_data.op_arrow());
    let module = WasmTrustedInstanceData::module(trusted_data.op_arrow());
    let function_index = WasmExportedFunctionData::function_index(function_data.op_arrow());
    let function: *const WasmFunction =
        vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize);
    let sig_id = WasmModule::canonical_sig_id(module, (*function).sig_index);
    let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_id);
    let mut wrapper_code = WasmExportWrapperCache::Get(isolate, sig_id);
    if wrapper_code.base.is_null() {
        Isolate::set_context(
            isolate,
            Tagged_Context::new_NativeContext(WasmTrustedInstanceData::native_context(trusted_data.op_arrow())),
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let trusted_data_handle =
            DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(trusted_data, isolate);
        let new_wrapper_code = JSToWasmWrapperCompilationUnit::CompileJSToWasmWrapper(isolate, sig);
        // Reset raw pointers still needed outside the slow path.
        wrapper_code = new_wrapper_code.op_deref();
        trusted_data = trusted_data_handle.op_deref();
        function_data = Tagged_WasmExportedFunctionData::new();
    }
    // Replace the wrapper for the function that triggered the tier-up.
    // This is to ensure that the wrapper is replaced, even if the function
    // is implicitly exported and is not part of the export_table.
    ReplaceJSToWasmWrapper(isolate, trusted_data, function_index, wrapper_code);
    // Iterate over all exports to replace eagerly the wrapper for all functions
    // that share the signature of the function that tiered up.
    let range_1: *const vector_WasmExport = &raw const (*module).export_table;
    for exp in rt::values(vector_WasmExport::begin_const(range_1).__i_, vector_WasmExport::end_const(range_1).__i_) {
        if exp.kind != kExternalFunction {
            continue;
        }
        let index = exp.index as i32;
        if index == function_index {
            continue;
        }
        let exp_function: *const WasmFunction =
            vector_WasmFunction::op_index_const(&raw const (*module).functions, index as usize);
        if !WasmModule::canonical_sig_id(module, (*exp_function).sig_index).op_eq(sig_id) {
            continue;
        }
        ReplaceJSToWasmWrapper(isolate, trusted_data, index, wrapper_code);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IsWasmExternalFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_IsWasmExternalFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsWasmExternalFunction(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            WasmExternalFunction::IsWasmExternalFunction(RuntimeArguments::op_index(&raw const args.base, 0)),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_TierUpWasmToJSWrapper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_TierUpWasmToJSWrapper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TierUpWasmToJSWrapper(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let import_data = DirectHandle_WasmImportData::new(
        SbxCast_WasmImportData_c8ad(
            TrustedCast_TrustedObject_Object_Tagged(
                RuntimeArguments::op_index(&raw const args.base, 0),
                SourceLocation::CurrentIfDebug(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    Isolate::set_context(
        isolate,
        Tagged_Context::new_NativeContext(WasmImportData::native_context(import_data.op_arrow().op_arrow().op_arrow())),
    );
    let sig = WasmImportData::sig(import_data.op_arrow().op_arrow().op_arrow());
    let mut code_ref_scope = rt::room!(WasmCodeRefScope);
    WasmCodeRefScope::ctor(&raw mut code_ref_scope);
    let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
    // Compile a wrapper for the target callable.
    let mut callable = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
        Cast_JSReceiver_0816(
            WasmImportData::callable(import_data.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let suspend = WasmImportData::suspend(import_data.op_arrow().op_arrow().op_arrow());
    // We don't need to care about exactness of the import here, because that
    // has already been validated (hence no kLinkError can happen here).
    let expected_type = CanonicalValueType::Ref(
        CanonicalSig::index(sig),
        SharedFlag::base_new_bool_ref_758fd(false),
        ref_type_kind::kFunction,
    );
    let mut resolved = rt::room!(ResolvedWasmImport);
    ResolvedWasmImport::ctor(
        &raw mut resolved,
        DirectHandle_WasmTrustedInstanceData::new(),
        -1,
        callable,
        expected_type,
        sig,
        well_known_import::kUninstantiated,
    );
    let kind = ResolvedWasmImport::kind(&raw const resolved);
    callable = ResolvedWasmImport::callable(&raw const resolved);
    let mut expected_arity =
        Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) as i32;
    if kind == import_call_kind::kJSFunction {
        expected_arity = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
            JSFunction::shared(
                Cast_JSFunction_d281(callable, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            )
            .op_arrow(),
        ) as i32;
    }
    // Lookup or compile a wrapper. The returned wrapper handle is not needed
    // because GetCompiled updates the code pointer table entry in-place.
    let cache = GetWasmImportWrapperCache();
    &mut rt::scoped(WasmWrapperCache_ImportWrapperCacheKey::GetCompiled(
        cache as *mut WasmWrapperCache_ImportWrapperCacheKey,
        isolate,
        ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend),
    ))
    .0 as *mut shared_ptr_WasmWrapperHandle;
    WasmWrapperCache_ImportWrapperCacheKey::PublishCounterUpdates(
        cache as *mut WasmWrapperCache_ImportWrapperCacheKey,
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTriggerTierUp(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmTriggerTierUp(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTriggerTierUp(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    {
        // The main code does not allocate, but interrupt handling below could.
        let trusted_data =
            TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
        let mut frame_finder = rt::room!(FrameFinder_WasmFrame);
        FrameFinder_WasmFrame::ctor(
            &raw mut frame_finder,
            isolate,
            std__initializer_list_Type_dbb81 {
                __begin_: &[StackFrame::EXIT] as *const [StackFrame_Type; 1] as *const StackFrame_Type,
                __size_: 1,
            },
        );
        let frame = FrameFinder_WasmFrame::frame(&raw mut frame_finder);
        let mut func_index = WasmFrame::GetInnermostFunctionIndex(frame);
        if (*v8_flags.p()).wasm_sync_tier_up.to_bool()
            && !(*v8_flags.p()).wasm_generate_compilation_hints.to_bool()
            && !(*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool()
        {
            if !NativeModule::HasCodeWithTier(
                WasmTrustedInstanceData::native_module(trusted_data.op_arrow()),
                func_index as u32,
                execution_tier::kTurbofan,
            ) {
                TierUpNowForTesting(isolate, trusted_data, func_index);
            }
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index =
                declared_function_index(WasmTrustedInstanceData::module(trusted_data.op_arrow()), func_index);
            __atomic_base_u32_0::store(
                &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_data.op_arrow())
                    .offset(array_index as isize))
                .base
                .base,
                (*v8_flags.p()).wasm_tiering_budget.to_i32() as u32,
                memory_order_relaxed,
            );
        } else if (*v8_flags.p()).wasm_generate_compilation_hints.to_bool()
            || (*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool()
        {
            // In this case, we do not tierup functions. However we have to remember
            // that we marked them for tierup.
            let _marked_for_tierup_mutex_guard = rt::scoped(MutexGuard::new(
                &raw mut (*(WasmTrustedInstanceData::module(trusted_data.op_arrow()) as *mut WasmModule))
                    .compilation_hints_mutex,
            ));
            unordered_set_u32::emplace_i32_ref(
                &raw mut (*(WasmTrustedInstanceData::module(trusted_data.op_arrow()) as *mut WasmModule))
                    .marked_for_tierup,
                &raw mut func_index,
            );
            // We call this function when the tiering budget runs out, so reset that
            // budget to appropriately delay the next call.
            let array_index =
                declared_function_index(WasmTrustedInstanceData::module(trusted_data.op_arrow()), func_index);
            __atomic_base_u32_0::store(
                &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_data.op_arrow())
                    .offset(array_index as isize))
                .base
                .base,
                (*v8_flags.p()).wasm_tiering_budget.to_i32() as u32,
                memory_order_relaxed,
            );
        } else {
            TriggerTierUp(isolate, trusted_data, func_index);
        }
    }
    // We're reusing this interrupt mechanism to interrupt long-running loops.
    let mut check = StackLimitCheck::new(isolate);
    // We don't need to handle stack overflows here, because the function that
    // performed this runtime call did its own stack check at its beginning.
    // However, we can't DCHECK(!check.JsHasOverflowed()) here, because the
    // additional stack space used by the CEntryStub and this runtime function
    // itself might have pushed us above the limit where a stack check would
    // fail.
    if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
        // Note: This might trigger a GC, which invalidates the {args} object (see
        // https://crbug.com/v8/13036#2).
        let result =
            StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
        if IsExceptionHole(result) {
            return result;
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmI32AtomicWait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmI32AtomicWait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmI32AtomicWait(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let memory_index = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let offset_double = RuntimeArguments::number_value_at(&raw const args.base, 2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = NumberToInt32(RuntimeArguments::op_index(&raw const args.base, 3));
    let timeout_ns = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 4),
        SourceLocation::CurrentIfDebug(),
    );
    let mut backing_store = WasmMemoryObject::backing_store(
        WasmTrustedInstanceData::memory_object(trusted_instance_data.op_arrow(), memory_index).op_arrow(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
        &raw mut backing_store,
    ))) || !Isolate::allow_atomics_wait(isolate)
    {
        return ThrowWasmError(
            isolate,
            message_template::kAtomicsOperationNotAllowed,
            initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"Atomics.wait".as_ptr(),
                    allocation_type::kYoung,
                ))] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            },
        );
    }
    FutexEmulation::WaitWasm32(
        isolate,
        CppGCManaged_BackingStore_Ptr::raw(&raw mut backing_store),
        offset,
        expected_value,
        BigInt::AsInt64(timeout_ns.op_arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn Runtime_WasmI64AtomicWait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmI64AtomicWait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmI64AtomicWait(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let memory_index = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let offset_double = RuntimeArguments::number_value_at(&raw const args.base, 2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let expected_value = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 3),
        SourceLocation::CurrentIfDebug(),
    );
    let timeout_ns = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 4),
        SourceLocation::CurrentIfDebug(),
    );
    let mut backing_store = WasmMemoryObject::backing_store(
        WasmTrustedInstanceData::memory_object(trusted_instance_data.op_arrow(), memory_index).op_arrow(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    // Trap if memory is not shared, or wait is not allowed on the isolate
    if !*SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
        &raw mut backing_store,
    ))) || !Isolate::allow_atomics_wait(isolate)
    {
        return ThrowWasmError(
            isolate,
            message_template::kAtomicsOperationNotAllowed,
            initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"Atomics.wait".as_ptr(),
                    allocation_type::kYoung,
                ))] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            },
        );
    }
    FutexEmulation::WaitWasm64(
        isolate,
        CppGCManaged_BackingStore_Ptr::raw(&raw mut backing_store),
        offset,
        BigInt::AsInt64(expected_value.op_arrow(), std::ptr::null_mut::<bool>()),
        BigInt::AsInt64(timeout_ns.op_arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn WasmManagedObjectWait_i32(
    isolate: *mut Isolate,
    object: Tagged_HeapObject,
    field_offset: i32,
    expected_value: i32,
    waitqueue: Tagged_HeapObject,
    timeout_ns: Tagged_BigInt,
) -> Tagged_Object {
    if !(*v8_flags.p()).wasm_skip_null_checks.to_bool()
        && (object.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base)
            || waitqueue.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base))
    {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapNullDereference,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    if !HeapLayout::InAnySharedSpace(object) || !Isolate::allow_atomics_wait(isolate) {
        let op_name: *const i8 =
            if IsWasmStruct_Tagged_HeapObject(object) { c"struct.wait".as_ptr() } else { c"array.wait".as_ptr() };
        return ThrowWasmError(
            isolate,
            message_template::kAtomicsOperationNotAllowed,
            initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    op_name,
                    allocation_type::kYoung,
                ))] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            },
        );
    }
    FutexEmulation::WaitWasmManagedObject_i32(
        isolate,
        object,
        field_offset,
        Cast_3548(waitqueue, SourceLocation::CurrentIfDebug()),
        expected_value,
        BigInt::AsInt64(timeout_ns.op_arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn WasmManagedObjectWait_isize(
    isolate: *mut Isolate,
    object: Tagged_HeapObject,
    field_offset: i32,
    expected_value: isize,
    waitqueue: Tagged_HeapObject,
    timeout_ns: Tagged_BigInt,
) -> Tagged_Object {
    if !(*v8_flags.p()).wasm_skip_null_checks.to_bool()
        && (object.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base)
            || waitqueue.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base))
    {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapNullDereference,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    if !HeapLayout::InAnySharedSpace(object) || !Isolate::allow_atomics_wait(isolate) {
        let op_name: *const i8 =
            if IsWasmStruct_Tagged_HeapObject(object) { c"struct.wait".as_ptr() } else { c"array.wait".as_ptr() };
        return ThrowWasmError(
            isolate,
            message_template::kAtomicsOperationNotAllowed,
            initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    op_name,
                    allocation_type::kYoung,
                ))] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            },
        );
    }
    FutexEmulation::WaitWasmManagedObject_isize(
        isolate,
        object,
        field_offset,
        Cast_3548(waitqueue, SourceLocation::CurrentIfDebug()),
        expected_value,
        BigInt::AsInt64(timeout_ns.op_arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn WasmManagedObjectWait_Tagged_Object(
    isolate: *mut Isolate,
    object: Tagged_HeapObject,
    field_offset: i32,
    expected_value: Tagged_Object,
    waitqueue: Tagged_HeapObject,
    timeout_ns: Tagged_BigInt,
) -> Tagged_Object {
    if !(*v8_flags.p()).wasm_skip_null_checks.to_bool()
        && (object.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base)
            || waitqueue.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base))
    {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapNullDereference,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    if !HeapLayout::InAnySharedSpace(object) || !Isolate::allow_atomics_wait(isolate) {
        let op_name: *const i8 =
            if IsWasmStruct_Tagged_HeapObject(object) { c"struct.wait".as_ptr() } else { c"array.wait".as_ptr() };
        return ThrowWasmError(
            isolate,
            message_template::kAtomicsOperationNotAllowed,
            initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    op_name,
                    allocation_type::kYoung,
                ))] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            },
        );
    }
    FutexEmulation::WaitWasmManagedObject_Tagged_Object(
        isolate,
        object,
        field_offset,
        Cast_3548(waitqueue, SourceLocation::CurrentIfDebug()),
        expected_value,
        BigInt::AsInt64(timeout_ns.op_arrow(), std::ptr::null_mut::<bool>()),
    )
}

pub unsafe fn Runtime_WasmManagedObjectWait32(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmManagedObjectWait32(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmManagedObjectWait32(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Cast_HeapObject_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let field_offset = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let expected_value: i32 = rt::f64_to_i32(RuntimeArguments::number_value_at(&raw const args.base, 2));
    let waitqueue = Cast_HeapObject_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 3),
        SourceLocation::CurrentIfDebug(),
    );
    let timeout_ns = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 4),
        SourceLocation::CurrentIfDebug(),
    );
    WasmManagedObjectWait_i32(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn Runtime_WasmManagedObjectWait64(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmManagedObjectWait64(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmManagedObjectWait64(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Cast_HeapObject_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let field_offset = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let expected_value = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 2),
        SourceLocation::CurrentIfDebug(),
    );
    let waitqueue = Cast_HeapObject_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 3),
        SourceLocation::CurrentIfDebug(),
    );
    let timeout_ns = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 4),
        SourceLocation::CurrentIfDebug(),
    );
    WasmManagedObjectWait_isize(
        isolate,
        object,
        field_offset,
        BigInt::AsInt64(expected_value.op_arrow(), std::ptr::null_mut::<bool>()),
        waitqueue,
        timeout_ns,
    )
}

pub unsafe fn Runtime_WasmManagedObjectWaitRef(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmManagedObjectWaitRef(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmManagedObjectWaitRef(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = Cast_HeapObject_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let field_offset = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let expected_value = RuntimeArguments::op_index(&raw const args.base, 2);
    let waitqueue = Cast_HeapObject_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 3),
        SourceLocation::CurrentIfDebug(),
    );
    let timeout_ns = Cast_BigInt_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 4),
        SourceLocation::CurrentIfDebug(),
    );
    WasmManagedObjectWait_Tagged_Object(isolate, object, field_offset, expected_value, waitqueue, timeout_ns)
}

pub unsafe fn Runtime_WasmWaitqueueNew(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmWaitqueueNew(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmWaitqueueNew(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Memory fence is implemented in Managed<>::From.
    let mut ptr = make_shared_FutexManagedObjectWaitList_0();
    let _ptr = rt::guard(&raw mut ptr);
    let managed = Managed_FutexManagedObjectWaitList::From(
        isolate,
        size_of::<FutexManagedObjectWaitList>(),
        shared_ptr_FutexManagedObjectWaitList::__Cr_new_shared_ptr_FutexManagedObjectWaitList_ref_cb6fe(ptr),
        allocation_type::kSharedOld,
    );
    Tagged_Object::new_TaggedImpl_1_usize(managed.op_deref().base.base)
}

pub unsafe fn ThrowTableOutOfBounds(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
) -> Tagged_Object {
    // Handle out-of-bounds access here in the runtime call, rather
    // than having the lower-level layers deal with JS exceptions.
    if Isolate::context(isolate).base.is_null() {
        Isolate::set_context(
            isolate,
            Tagged_Context::new_NativeContext(WasmTrustedInstanceData::native_context(
                trusted_instance_data.op_arrow().op_arrow().op_arrow(),
            )),
        );
    }
    ThrowWasmError(isolate, message_template::kWasmTrapTableOutOfBounds, initializer_list_DirectHandle_Object::new())
}

pub unsafe fn Runtime_WasmRefFunc(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmRefFunc(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmRefFunc(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let function_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    Tagged_Object::new_TaggedImpl_1_usize(
        WasmTrustedInstanceData::GetOrCreateFuncRef(
            isolate,
            trusted_instance_data,
            function_index as i32,
            kOnlyInternalFunction,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_WasmInternalFunctionCreateExternal(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmInternalFunctionCreateExternal(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmInternalFunctionCreateExternal(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(14564): Pass WasmFuncRef here instead of WasmInternalFunction.
    let internal = DirectHandle_WasmInternalFunction::new(
        TrustedCast_66ff(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(WasmInternalFunction::GetOrCreateExternal(internal).op_deref().base.base)
}

pub unsafe fn Runtime_WasmFunctionTableGet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmFunctionTableGet(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmFunctionTableGet(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let table_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let entry_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let table = direct_handle_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                table_index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if !WasmTableObject::is_in_bounds(table.op_arrow().op_arrow().op_arrow(), entry_index) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapTableOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    WasmTableObject::Get(isolate, table, entry_index).op_deref()
}

pub unsafe fn Runtime_WasmFunctionTableSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmFunctionTableSet(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmFunctionTableSet(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let table_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let entry_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let element = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 3),
        isolate,
    );
    let table = direct_handle_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                table_index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if !WasmTableObject::is_in_bounds(table.op_arrow().op_arrow().op_arrow(), entry_index) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapTableOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.op_arrow(), table_index),
        isolate,
    );
    WasmTableObject::Set(isolate, table, dispatch_table, entry_index, element);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTableInit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmTableInit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTableInit(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let table_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let elem_segment_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let dst = RuntimeArguments::positive_smi_value_at(&raw const args.base, 3);
    let src = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    let count = RuntimeArguments::positive_smi_value_at(&raw const args.base, 5);
    let mut opt_error = WasmTrustedInstanceData::InitTableEntries(
        isolate,
        trusted_instance_data,
        table_index,
        elem_segment_index,
        dst,
        src,
        count,
    );
    if opt_error.base.base.base.base.base.has_value() {
        return ThrowWasmError(
            isolate,
            *optional_MessageTemplate::value(&raw mut opt_error),
            initializer_list_DirectHandle_Object::new(),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTableCopy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmTableCopy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTableCopy(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let table_dst_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let table_src_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let dst = RuntimeArguments::positive_smi_value_at(&raw const args.base, 3);
    let src = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    let count = RuntimeArguments::positive_smi_value_at(&raw const args.base, 5);
    let oob: bool = !WasmTrustedInstanceData::CopyTableEntries(
        isolate,
        trusted_instance_data,
        table_dst_index,
        table_src_index,
        dst,
        src,
        count,
    );
    if oob {
        return ThrowTableOutOfBounds(isolate, trusted_instance_data);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTableGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmTableGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTableGrow(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let table_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 2),
        isolate,
    );
    let delta = RuntimeArguments::positive_smi_value_at(&raw const args.base, 3);
    let table = DirectHandle_WasmTableObject::new_Tagged_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                table_index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.op_arrow(), table_index),
        isolate,
    );
    let result = WasmTableObject::Grow(isolate, table, dispatch_table, delta, value);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result).base)
}

pub unsafe fn Runtime_WasmTableFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmTableFill(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTableFill(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let table_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let start = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 3),
        isolate,
    );
    let count = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    let table = DirectHandle_WasmTableObject::new_Tagged_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                table_index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let table_size = WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow()) as u32;
    if start > table_size {
        return ThrowTableOutOfBounds(isolate, trusted_instance_data);
    }
    // Even when table.fill goes out-of-bounds, as many entries as possible are
    // put into the table. Only afterwards we trap.
    let fill_count: u32 = count.min(table_size.wrapping_sub(start));
    if fill_count < count {
        return ThrowTableOutOfBounds(isolate, trusted_instance_data);
    }
    let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
        WasmTrustedInstanceData::dispatch_table(trusted_instance_data.op_arrow().op_arrow().op_arrow(), table_index),
        isolate,
    );
    WasmTableObject::Fill(isolate, table, dispatch_table, start, value, fill_count);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

// Returns true if any breakpoint was hit, false otherwise.
pub unsafe fn ExecuteWasmDebugBreaks(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    frame: *mut WasmFrame,
) -> bool {
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        WasmModuleObject::script(
            WasmTrustedInstanceData::module_object(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ),
        isolate,
    );
    let debug_info = NativeModule::GetDebugInfo(WasmTrustedInstanceData::native_module(
        trusted_instance_data.op_arrow().op_arrow().op_arrow(),
    ));
    // Enter the debugger.
    let mut debug_scope = rt::room!(DebugScope);
    DebugScope::ctor(&raw mut debug_scope, Isolate::debug(isolate));
    let _debug_scope = rt::guard(&raw mut debug_scope);
    // Check for instrumentation breakpoints first, but still execute regular
    // breakpoints afterwards.
    let mut paused_on_instrumentation: bool = false;
    if Script::break_on_entry(script.op_arrow().op_arrow().op_arrow()) {
        let maybe_on_entry_breakpoints = WasmScript::CheckBreakPoints(
            isolate,
            script,
            WasmScript::kOnEntryBreakpointPosition,
            StackFrame::id(frame as *const StackFrame),
        );
        Script::set_break_on_entry(script.op_arrow().op_arrow().op_arrow(), false);
        // Update the "break_on_entry" flag on all live instances.
        let weak_instance_list = Script::wasm_weak_instance_list(script.op_arrow().op_arrow().op_arrow());
        let weak_instance_len =
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(weak_instance_list.op_arrow()));
        for i in 0..weak_instance_len {
            if WeakArrayList::Get(weak_instance_list.op_arrow(), i).base.IsCleared() {
                continue;
            }
            WasmTrustedInstanceData::set_break_on_entry(
                WasmInstanceObject::trusted_data(
                    Cast_08a9(
                        WeakArrayList::Get(weak_instance_list.op_arrow(), i).base.GetHeapObject(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
                false as u8,
            );
        }
        if !maybe_on_entry_breakpoints.is_null() {
            Debug::OnInstrumentationBreak(Isolate::debug(isolate));
            if Debug::has_scheduled_restart_frame(Isolate::debug(isolate)) {
                return true;
            }
            paused_on_instrumentation = true;
        }
    }
    // Check whether we hit a breakpoint.
    let mut breakpoints = DirectHandle_FixedArray::new();
    if Debug::break_points_active(Isolate::debug(isolate))
        && WasmScript::CheckBreakPoints(
            isolate,
            script,
            ((**(frame as *const *const WasmFrame_vtable)).position)(frame),
            StackFrame::id(frame as *const StackFrame),
        )
        .ToHandle_FixedArray(&raw mut breakpoints)
    {
        DebugInfo::ClearStepping(debug_info, isolate);
        let step_action = Debug::last_step_action(Isolate::debug(isolate));
        let break_reasons = Debug::scheduled_break_on_next_function_call(Isolate::debug(isolate));
        Debug::ClearStepping(Isolate::debug(isolate));
        // We hit one or several breakpoints. Notify the debug listeners.
        Debug::OnDebugBreak(Isolate::debug(isolate), breakpoints, step_action, break_reasons);
        return true;
    }
    if DebugInfo::IsStepping(debug_info, frame) && !DebugInfo::IsFrameBlackboxed(debug_info, frame) {
        DebugInfo::ClearStepping(debug_info, isolate);
        let step_action = Debug::last_step_action(Isolate::debug(isolate));
        let break_reasons = Debug::scheduled_break_on_next_function_call(Isolate::debug(isolate));
        Debug::ClearStepping(Isolate::debug(isolate));
        if Debug::ContinueSteppingIfSkipped(Isolate::debug(isolate), step_action) {
            return true;
        }
        Debug::OnDebugBreak(
            Isolate::debug(isolate),
            DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            step_action,
            break_reasons,
        );
        return true;
    }
    paused_on_instrumentation
}

pub unsafe fn Runtime_WasmDebugBreak(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmDebugBreak(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmDebugBreak(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut frame_finder = rt::room!(FrameFinder_WasmFrame);
    FrameFinder_WasmFrame::ctor(
        &raw mut frame_finder,
        isolate,
        std__initializer_list_Type_dbb81 {
            __begin_: &[StackFrame::EXIT, StackFrame::WASM_DEBUG_BREAK] as *const [StackFrame_Type; 2]
                as *const StackFrame_Type,
            __size_: 2,
        },
    );
    let frame = FrameFinder_WasmFrame::frame(&raw mut frame_finder);
    let trusted_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame),
        isolate,
    );
    Isolate::set_context(
        isolate,
        Tagged_Context::new_NativeContext(WasmTrustedInstanceData::native_context(
            trusted_data.op_arrow().op_arrow().op_arrow(),
        )),
    );
    if !ExecuteWasmDebugBreaks(isolate, trusted_data, frame) {
        // We did not hit a breakpoint. If we are in stepping code, but the user did
        // not request stepping, clear this (to save further calls into this runtime
        // function).
        let debug_info = NativeModule::GetDebugInfo(WasmTrustedInstanceData::native_module(
            trusted_data.op_arrow().op_arrow().op_arrow(),
        ));
        DebugInfo::ClearStepping_WasmFrame_ptr(debug_info, frame);
    }
    if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
        return Isolate::TerminateExecution(isolate);
    }
    // Execute a stack check before leaving this function. This is to handle any
    // interrupts set by the debugger (e.g. termination), but also to execute Wasm
    // code GC to get rid of temporarily created Wasm code.
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
        let interrupt_object =
            StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
        // Interrupt handling can create an exception, including the
        // termination exception.
        if IsExceptionHole(interrupt_object) {
            return interrupt_object;
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn WasmArrayCopyImpl(
    isolate: *mut Isolate,
    dst_array: Tagged_WasmArray,
    dst_index: u32,
    src_array: Tagged_WasmArray,
    src_index: u32,
    length: u32,
) -> Tagged_Object {
    let overlapping_ranges: bool = dst_array.base.base.ptr() == src_array.base.base.ptr()
        && if dst_index < src_index {
            dst_index.wrapping_add(length) > src_index
        } else {
            src_index.wrapping_add(length) > dst_index
        };
    let element_type = WasmTypeInfo::element_type(
        Map::wasm_type_info(HeapObject::map(&raw const (*src_array.op_arrow()).base.base.base).op_arrow()).op_arrow(),
    );
    if element_type.base.is_ref() {
        let dst_slot = WasmArray::ElementSlot(dst_array.op_arrow(), dst_index);
        let src_slot = WasmArray::ElementSlot(src_array.op_arrow(), src_index);
        if overlapping_ranges {
            Heap::MoveRange_CompressedObjectSlot(
                Isolate::heap(isolate),
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Heap::CopyRange_CompressedObjectSlot(
                Isolate::heap(isolate),
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                UPDATE_WRITE_BARRIER,
            );
        }
    } else {
        let dst = WasmArray::ElementAddress(dst_array.op_arrow(), dst_index) as *mut rt::c_void;
        let src = WasmArray::ElementAddress(src_array.op_arrow(), src_index) as *mut rt::c_void;
        let copy_size = length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize;
        if overlapping_ranges {
            MemMove(dst, src, copy_size);
        } else {
            MemCopy(dst, src, copy_size);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmArrayCopy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmArrayCopy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmArrayCopy(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let dst_array = Cast_WasmArray_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let dst_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let src_array = Cast_WasmArray_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 2),
        SourceLocation::CurrentIfDebug(),
    );
    let src_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 3);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    WasmArrayCopyImpl(isolate, dst_array, dst_index, src_array, src_index, length)
}

pub unsafe fn Runtime_WasmAllocateDescriptorStruct(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmAllocateDescriptorStruct(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmAllocateDescriptorStruct(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        Cast_Map_Object_Tagged(RuntimeArguments::op_index(&raw const args.base, 1), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let type_index =
        ModuleTypeIndex { base: TypeIndex { index: RuntimeArguments::positive_smi_value_at(&raw const args.base, 2) } };
    let first_field = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 3),
        isolate,
    );
    if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            WasmCustomMap::AllocateUninitialized(isolate, trusted_data, type_index, map, first_field)
                .op_deref()
                .base
                .base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        WasmStruct::AllocateDescriptorUninitialized(isolate, trusted_data, type_index, map, first_field)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_WasmArrayNewSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmArrayNewSegment(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmArrayNewSegment(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let is_numeric: bool = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1) == 0;
    let segment_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let offset = RuntimeArguments::positive_smi_value_at(&raw const args.base, 3);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    let rtt = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        Cast_Map_Object_Tagged(RuntimeArguments::op_index(&raw const args.base, 5), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let type_info = Map::wasm_type_info(rtt.op_arrow().op_arrow().op_arrow());
    let element_type = WasmTypeInfo::element_type(type_info.op_arrow());
    let allocation: AllocationType =
        if *SharedFlag::to_bool_ref(&WasmTypeInfo::type_(type_info.op_arrow()).base.is_shared()) {
            allocation_type::kSharedOld
        } else {
            allocation_type::kYoung
        };
    let element_size = element_type.base.value_kind_size() as u32;
    // This check also implies no overflow.
    if length > WasmArray::MaxLength(element_size) as u32 {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapArrayTooLarge,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    if is_numeric {
        // No chance of overflow due to the check a few lines above.
        let length_in_bytes: u32 = length.wrapping_mul(element_size);
        let segment_source = PodArrayBase_WireBytesRef_TrustedByteArray::get(
            WasmTrustedInstanceData::data_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
            segment_index,
        );
        if !IsInBounds_u32(offset, length_in_bytes, segment_source.length()) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapDataSegmentOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
        }
        let source: Vector_const_u8 = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
            trusted_instance_data.op_arrow().op_arrow().op_arrow(),
        ))
        .op_add(segment_source.offset() as usize)
        .op_add(offset as usize);
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewWasmArrayFromMemory(Isolate::factory(isolate), length, rtt, allocation, element_type, source)
                .op_deref()
                .base
                .base,
        )
    } else {
        let elem_segment_raw = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                segment_index,
            ),
            isolate,
        );
        let module_elem_segment = vector_WasmElemSegment::op_index(
            &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow()))
                .elem_segments,
            segment_index as usize,
        );
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if IsFixedArray(elem_segment_raw.op_deref()) {
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*Cast_FixedArray_Object_DirectHandle(elem_segment_raw, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow())
                .base
                .base,
            ))
        } else {
            (*module_elem_segment).element_count
        };
        if !IsInBounds_usize(offset as usize, length as usize, segment_length as usize) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapElementSegmentOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
        }
        let result = Factory::NewWasmArrayFromElementSegment(
            Isolate::factory(isolate),
            trusted_instance_data,
            segment_index,
            offset,
            length,
            rtt,
            allocation,
            element_type,
        );
        if IsSmi_Tagged_Object(result.op_deref()) {
            ThrowWasmError(
                isolate,
                Cast_Smi_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).value(),
                initializer_list_DirectHandle_Object::new(),
            )
        } else {
            result.op_deref()
        }
    }
}

pub unsafe fn WasmArrayInitSegmentImpl(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    is_numeric: bool,
    segment_index: u32,
    array: DirectHandle_WasmArray,
    array_index: u32,
    segment_offset: u32,
    length: u32,
) -> Tagged_Object {
    let element_type = WasmTypeInfo::element_type(
        Map::wasm_type_info(
            HeapObject::map(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
        )
        .op_arrow(),
    );
    if is_numeric {
        if !IsInBounds_u32(array_index, length, WasmArray::length(array.op_arrow().op_arrow().op_arrow())) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapArrayOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
        }
        // No chance of overflow, due to the check above and the limit in array
        // length.
        let length_in_bytes: u32 = length.wrapping_mul(element_type.base.value_kind_size() as u32);
        let segment_source = PodArrayBase_WireBytesRef_TrustedByteArray::get(
            WasmTrustedInstanceData::data_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
            segment_index,
        );
        if !IsInBounds_u32(segment_offset, length_in_bytes, segment_source.length()) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapDataSegmentOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
        }
        let wire_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
            trusted_instance_data.op_arrow().op_arrow().op_arrow(),
        ));
        let source: *const u8 =
            wire_bytes.begin().offset(segment_source.offset() as isize).offset(segment_offset as isize);
        let dest = WasmArray::ElementAddress(array.op_arrow().op_arrow().op_arrow(), array_index) as *mut rt::c_void;
        MemCopy(dest, source as *const rt::c_void, length_in_bytes as usize);
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                .op_deref()
                .base
                .base,
        )
    } else {
        let elem_segment_raw = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                segment_index,
            ),
            isolate,
        );
        let module_elem_segment = vector_WasmElemSegment::op_index(
            &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow()))
                .elem_segments,
            segment_index as usize,
        );
        // If the segment is initialized in the instance, we have to get its length
        // from there, as it might have been dropped. If the segment is
        // uninitialized, we need to fetch its length from the module.
        let segment_length: u32 = if IsFixedArray(elem_segment_raw.op_deref()) {
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*Cast_FixedArray_Object_DirectHandle(elem_segment_raw, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow())
                .base
                .base,
            ))
        } else {
            (*module_elem_segment).element_count
        };
        if !IsInBounds_usize(segment_offset as usize, length as usize, segment_length as usize) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapElementSegmentOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
        }
        if !IsInBounds_u32(array_index, length, WasmArray::length(array.op_arrow().op_arrow().op_arrow())) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapArrayOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
        }
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let mut opt_error =
            InitializeElementSegment(isolate, trusted_instance_data, segment_index, kOnlyInternalFunction);
        if opt_error.base.base.base.base.base.has_value() {
            return ThrowWasmError(
                isolate,
                *optional_MessageTemplate::value(&raw mut opt_error),
                initializer_list_DirectHandle_Object::new(),
            );
        }
        let elements = direct_handle_FixedArray(
            Cast_FixedArray_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    WasmTrustedInstanceData::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    segment_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if length > 0 {
            Heap::CopyRange_CompressedObjectSlot(
                Isolate::heap(isolate),
                array.op_deref().base,
                WasmArray::ElementSlot(array.op_arrow().op_arrow().op_arrow(), array_index),
                TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    segment_offset,
                ),
                length,
                UPDATE_WRITE_BARRIER,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                .op_deref()
                .base
                .base,
        )
    }
}

pub unsafe fn Runtime_WasmArrayInitSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmArrayInitSegment(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmArrayInitSegment(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let is_numeric: bool = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1) == 0;
    let segment_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let array = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 3),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let array_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    let segment_offset = RuntimeArguments::positive_smi_value_at(&raw const args.base, 5);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 6);
    WasmArrayInitSegmentImpl(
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

pub unsafe fn Runtime_WasmAllocateSuspender(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmAllocateSuspender(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmAllocateSuspender(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let suspender = Factory::NewWasmSuspenderObjectInitialized(Isolate::factory(isolate));
    // Update the stack state.
    let mut target_stack = StackPool::GetOrAllocate(Isolate::stack_pool(isolate));
    let _target_stack = rt::guard(&raw mut target_stack);
    (*StackMemory::jmpbuf(target_stack.op_arrow())).parent = std::ptr::null_mut::<StackMemory>();
    (*StackMemory::jmpbuf(target_stack.op_arrow())).stack_limit = StackMemory::jslimit(target_stack.op_arrow());
    (*StackMemory::jmpbuf(target_stack.op_arrow())).sp = StackMemory::base(target_stack.op_arrow());
    (*StackMemory::jmpbuf(target_stack.op_arrow())).fp = kNullAddress;
    (*StackMemory::jmpbuf(target_stack.op_arrow())).state = JumpBuffer::Suspended;
    (*StackMemory::jmpbuf(target_stack.op_arrow())).is_on_central_stack = false;
    if (*v8_flags.p()).wasm_wasmfx.to_bool() {
        // For now JSPI does not use the WasmStackObject, and it is only set here
        // because it is expected by WasmFX.
        StackMemory::set_stack_obj(
            target_stack.op_arrow(),
            Factory::NewWasmStackObject(Isolate::factory(isolate), target_stack.get()).op_deref(),
        );
    }
    // Update the suspender state.
    let active_suspender = IsolateData::active_suspender(Isolate::isolate_data(isolate));
    WasmSuspenderObject::set_stack(
        active_suspender.op_arrow(),
        IsolateData::active_stack(Isolate::isolate_data(isolate)),
    );
    WasmSuspenderObject::set_parent(suspender.op_arrow().op_arrow().op_arrow(), active_suspender, UPDATE_WRITE_BARRIER);
    WasmSuspenderObject::set_stack(suspender.op_arrow().op_arrow().op_arrow(), target_stack.get());
    // The active stack is updated in {Isolate::SwitchStacks}.
    IsolateData::set_active_suspender(Isolate::isolate_data(isolate), suspender.op_deref());
    StackMemory::set_index(target_stack.op_arrow(), vector_unique_ptr_StackMemory::size(Isolate::wasm_stacks(isolate)));
    vector_unique_ptr_StackMemory::emplace_back_unique_ptr_StackMemory(
        Isolate::wasm_stacks(isolate),
        &raw mut target_stack,
    );
    // Stack limit will be updated in WasmReturnPromiseOnSuspendAsm builtin.
    Tagged_Object::new_TaggedImpl_1_usize(suspender.op_deref().base.base)
}

pub unsafe fn GetWasmFrameCount(isolate: *mut Isolate, suspender: Tagged_WasmSuspenderObject) -> i32 {
    let mut count: i32 = 0;
    {
        let mut it = rt::room!(StackFrameIterator);
        StackFrameIterator::ctor(&raw mut it, isolate);
        while !StackFrameIteratorBase::done(&raw const it.base) {
            let frame = StackFrameIterator::frame(&raw const it);
            if StackFrame::is_wasm(frame) {
                let wasm_frame = WasmFrame::cast(frame);
                {
                    rt::large_temp!(t_1, FrameSummaries);
                    count = count.wrapping_add(FrameSummaries::size({
                        WasmFrame::Summarize(t_1.p(), wasm_frame, AllowAllocation::new(true));
                        t_1.live()
                    }));
                }
            } else if StackFrame::is_javascript(frame) {
                break;
            }
            StackFrameIterator::Advance(&raw mut it);
        }
    }
    count
}

pub unsafe fn Runtime_WasmSuspended(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmSuspended(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmSuspended(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let awaited_promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
        Cast_JSPromise_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let suspender = DirectHandle_WasmSuspenderObject::new_Tagged_WasmSuspenderObject(
        TrustedCast_eb33(RuntimeArguments::op_index(&raw const args.base, 1), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let throwaway = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromiseWithoutHook(Isolate::factory(isolate)));
    let skip_frame_count = GetWasmFrameCount(isolate, suspender.op_deref());
    Isolate::OnAsyncFunctionSuspended(isolate, throwaway, awaited_promise, skip_frame_count);
    JSPromise::set_has_handler(throwaway.op_arrow().op_arrow().op_arrow(), true);
    if Debug::is_active(Isolate::debug(isolate)) {
        let promise_obj = Tagged_Object::new_TaggedImpl_1_usize(
            WasmSuspenderObject::promise(suspender.op_arrow().op_arrow().op_arrow()).base.base,
        );
        if IsJSPromise(promise_obj) {
            let outer_promise = DirectHandle_JSPromise::new_Tagged_JSPromise(
                Cast_JSPromise_Object_Tagged(promise_obj, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSPromise(throwaway),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::promise_handled_by_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(outer_promise),
                store_origin::kMaybeKeyed,
                Just_ShouldThrow_148(kThrowOnError),
            )
            .Check();
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(throwaway.op_deref().base.base)
}

pub unsafe fn Runtime_ClearWasmSuspenderResumeField(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_ClearWasmSuspenderResumeField(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ClearWasmSuspenderResumeField(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::check!(
        (*v8_flags.p()).stress_wasm_stack_switching.to_bool(),
        V8_Fatal,
        c"v8_flags.stress_wasm_stack_switching"
    );
    let suspender =
        TrustedCast_eb33(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    WasmSuspenderObject::set_resume(
        suspender.op_arrow(),
        Tagged_JSObjectOrUndefined::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup {
    pub base: Decoder,
    pub isolate_: *mut Isolate,
    pub method_wrapper_: DirectHandle_SharedFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup_vtable {
    pub destroy: unsafe fn(*mut PrototypesSetup),
    pub delete: unsafe fn(*mut PrototypesSetup),
    pub onFirstError: unsafe fn(*mut PrototypesSetup),
    pub NextFunctionInternal: unsafe fn(*mut PrototypesSetup) -> DirectHandle_Object,
    pub HasMoreFunctions: unsafe fn(*mut PrototypesSetup) -> bool,
    pub NextPrototypeInternal: unsafe fn(*mut PrototypesSetup) -> DirectHandle_Object,
    pub HasMorePrototypes: unsafe fn(*mut PrototypesSetup) -> bool,
    pub PrototypeByIndex: unsafe fn(*mut PrototypesSetup, u32) -> DirectHandle_Object,
}

pub static PrototypesSetup_VTABLE: rt::Const<(rt::VTable<PrototypesSetup_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrototypesSetup_vtable {
        destroy: PrototypesSetup::dtor,
        delete: |p0| unsafe {
            PrototypesSetup::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
        NextFunctionInternal: |p0| rt::pure_virtual(),
        HasMoreFunctions: |p0| rt::pure_virtual(),
        NextPrototypeInternal: |p0| rt::pure_virtual(),
        HasMorePrototypes: |p0| rt::pure_virtual(),
        PrototypeByIndex: |p0, p1| rt::pure_virtual(),
    },
},));

impl PrototypesSetup {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Decoder::dtor(this as *mut Decoder); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup_Method {
    pub kind: PrototypesSetup_Method_Kind,
    pub is_static: bool,
    pub name: Vector_const_u8,
}

pub type PrototypesSetup_Method_Kind = u8;
impl PrototypesSetup_Method {
    pub const kMethod: PrototypesSetup_Method_Kind = 0;
    pub const kGetter: PrototypesSetup_Method_Kind = 1;
    pub const kSetter: PrototypesSetup_Method_Kind = 2;
}

impl PrototypesSetup {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: Vector_const_u8) {
        Decoder::ctor(this as *mut Decoder, data, 0);
        (*this).base.vptr = &raw const PrototypesSetup_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).method_wrapper_ = DirectHandle_SharedFunctionInfo::new();
        // kLength == 0 may look weird, but it's what you'd get for
        // function wrapper(...args) { return wasm_func(this, ...args); }.
        (*this).method_wrapper_ =
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
                Isolate::factory((*this).isolate_),
                MaybeDirectHandle_String_::new(),
                builtin::WasmMethodWrapper,
                PrototypesSetup_ctor_kLength,
                kDontAdapt,
                function_kind::kNormalFunction,
            ));
        SharedFunctionInfo::set_native((*this).method_wrapper_.op_arrow().op_arrow().op_arrow(), true);
        SharedFunctionInfo::set_language_mode(
            (*this).method_wrapper_.op_arrow().op_arrow().op_arrow(),
            language_mode::kStrict,
        );
    }
}

// kLength == 0 may look weird, but it's what you'd get for
// function wrapper(...args) { return wasm_func(this, ...args); }.
pub const PrototypesSetup_ctor_kLength: i32 = 0;

impl PrototypesSetup {
    #[inline]
    pub unsafe fn ReadUtf8String(this: *mut Self, bytes: Vector_const_u8) -> MaybeDirectHandle_String_ {
        let mut result = DirectHandle_String_::new();
        if !Factory::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
            Isolate::factory(Self::isolate(this)),
            bytes,
            utf8_variant::kUtf8,
            allocation_type::kYoung,
        )
        .ToHandle_String__DirectHandle_String__ptr(&raw mut result)
        {
            return MaybeDirectHandle_String_::new();
        }
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(
            Factory::InternalizeString_String__DirectHandle_String_(Isolate::factory(Self::isolate(this)), result),
        )
    }

    #[inline]
    pub unsafe fn SetupPrototypes(this: *mut Self, constructors: DirectHandle_Object) -> Tagged_Object {
        let num_prototypes = Decoder::consume_u32v(this as *mut Decoder, c"number of prototypes".as_ptr());
        let for_with_handle_isolate = Self::isolate(this);
        let mut proto_index: u32 = 0;
        let mut should_exit: bool = !(proto_index < num_prototypes && Decoder::ok(this as *const Decoder));
        let mut for_with_handle_limit: u32 = proto_index.wrapping_add(1024);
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
                    let mut prototype_is_null: bool = false;
                    let mut prototype = DirectHandle_JSReceiver::new();
                    if !Self::NextPrototype(this, &raw mut prototype_is_null).To_JSReceiver(&raw mut prototype)
                        && !prototype_is_null
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                        );
                    }
                    let has_constructor = Decoder::consume_u32v(this as *mut Decoder, c"constructor".as_ptr());
                    if !Decoder::ok(this as *const Decoder) {
                        break;
                    }
                    if has_constructor == 1 {
                        if prototype_is_null {
                            Isolate::Throw(
                                Self::isolate(this),
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_Null_c83b(
                                        Isolate::factory(Self::isolate(this)),
                                        message_template::kNonObjectPropertyStoreWithProperty,
                                        FactoryBase_Factory::null_value(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                                        ),
                                        FactoryBase_Factory::constructor_string(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                                        ),
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        let mut constructor = DirectHandle_JSFunction::new();
                        if !Self::NextFunction(this).To_JSFunction(&raw mut constructor) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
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
                        let wrapped_constructor = Self::InstallConstructor(
                            this,
                            prototype,
                            constructor,
                            Vector_const_u8::new_u8_ptr(name_start, name_length as usize),
                            constructors,
                        );
                        if wrapped_constructor.is_null() {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        let num_statics = Decoder::consume_u32v(this as *mut Decoder, c"number of statics".as_ptr());
                        if !Decoder::ok(this as *const Decoder) {
                            break;
                        }
                        if num_statics != 0 {
                            if num_statics as usize > kMaxConfigureAllStaticProperties {
                                Isolate::Throw(
                                    Self::isolate(this),
                                    Tagged_Object::new_TaggedImpl_1_usize(
                                        Factory::NewRangeError_Handle_String_(
                                            Isolate::factory(Self::isolate(this)),
                                            message_template::kOutOfMemory,
                                            FactoryBase_Factory::NewStringFromAsciiChecked(
                                                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                                                c"too many constructor properties in configureAll".as_ptr(),
                                                allocation_type::kYoung,
                                            ),
                                        )
                                        .op_deref()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return Tagged_Object::new_TaggedImpl_1_usize(
                                    ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                                );
                            }
                            Self::ToDictionaryMode(
                                this,
                                DirectHandle_JSObject::new_JSFunction_DirectHandle_JSFunction(wrapped_constructor),
                                num_statics as i32,
                            );
                            for _ in 0..num_statics {
                                let method = Self::NextMethod(this, true);
                                if !Decoder::ok(this as *const Decoder) {
                                    break;
                                }
                                let mut function = DirectHandle_JSFunction::new();
                                if !Self::NextFunction(this).To_JSFunction(&raw mut function)
                                    || !Self::InstallMethod(
                                        this,
                                        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(
                                            wrapped_constructor,
                                        ),
                                        method,
                                        function,
                                    )
                                {
                                    return Tagged_Object::new_TaggedImpl_1_usize(
                                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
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
                    if num_methods as usize > kMaxConfigureAllMethods {
                        Isolate::Throw(
                            Self::isolate(this),
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewRangeError_Handle_String_(
                                    Isolate::factory(Self::isolate(this)),
                                    message_template::kOutOfMemory,
                                    FactoryBase_Factory::NewStringFromAsciiChecked(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                                        c"too many methods in configureAll".as_ptr(),
                                        allocation_type::kYoung,
                                    ),
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                        );
                    }
                    // Important: installing {constructor} on {constructors} can invoke
                    // user code. Only determine fast path eligibility and invalidate
                    // prototype chains after that.
                    let mut fast_path: bool = false;
                    let mut dictionary = DirectHandle_NameDictionary::new();
                    if !prototype_is_null {
                        if num_methods > 0 && IsJSObject_Tagged_HeapObject(prototype.op_deref().base) {
                            let proto =
                                Cast_JSObject_JSReceiver_DirectHandle(prototype, SourceLocation::CurrentIfDebug());
                            Self::ToDictionaryMode(this, proto, num_methods as i32);
                            let map = HeapObject::map(&raw const (*proto.op_arrow().op_arrow().op_arrow()).base.base);
                            if Map::instance_type(map.op_arrow()) == JS_OBJECT_TYPE {
                                dictionary = direct_handle_NameDictionary(
                                    JSReceiver::property_dictionary(
                                        proto.op_arrow().op_arrow().op_arrow() as *const JSReceiver
                                    ),
                                    (*this).isolate_,
                                );
                                if Map::is_extensible(map.op_arrow())
                                    && HashTableBase::NumberOfElements(
                                        &raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base,
                                    ) == 0
                                {
                                    // Prepare the fast path by invalidating any ICs that might
                                    // already rely on this prototype.
                                    JSObject::InvalidatePrototypeChains(map);
                                    fast_path = true;
                                }
                            }
                        }
                    } else if num_methods > 0 {
                        Isolate::Throw(
                            Self::isolate(this),
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewTypeError_Handle_Null_c83b(
                                    Isolate::factory(Self::isolate(this)),
                                    message_template::kNonObjectPropertyStoreWithProperty,
                                    FactoryBase_Factory::null_value(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                                    ),
                                    FactoryBase_Factory::constructor_string(
                                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                                    ),
                                )
                                .op_deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                        );
                    }
                    let mut last_name = Vector_const_u8::new();
                    let mut getter = DirectHandle_JSFunction::new();
                    let mut setter = DirectHandle_JSFunction::new();
                    for _ in 0..num_methods {
                        let method = Self::NextMethod(this, false);
                        if !Decoder::ok(this as *const Decoder) {
                            break;
                        }
                        let mut function = DirectHandle_JSFunction::new();
                        if !Self::NextFunction(this).To_JSFunction(&raw mut function) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        // Wrap the function to pass the JS receiver as first Wasm param.
                        let context = Factory::NewBuiltinContext(
                            Isolate::factory((*this).isolate_),
                            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
                            kMethodWrapperContextLength,
                        );
                        Context::SetNoCell(
                            context.op_arrow().op_arrow().op_arrow(),
                            kMethodWrapperContextSlot,
                            Tagged_Object::new_TaggedImpl_1_usize(function.op_deref().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                        {
                            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                            Factory_JSFunctionBuilder::ctor(
                                &raw mut t_1,
                                (*this).isolate_,
                                Self::method_wrapper(this),
                                context,
                            );
                            function = DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                                Factory_JSFunctionBuilder::set_map(
                                    &raw mut t_1,
                                    DirectHandle_Map::new_Map(Isolate::function_with_readonly_prototype_map(
                                        (*this).isolate_,
                                    )),
                                ),
                            ));
                        }
                        if fast_path {
                            let bailout = Self::MayBeArrayIndex(this, method.name);
                            // If we have pending accessors, and we're moving on to something
                            // else, install them now.
                            if (!getter.is_null() || !setter.is_null())
                                && (!method.name.op_eq(last_name)
                                    || method.kind == PrototypesSetup_Method::kMethod
                                    || bailout)
                            {
                                if !Self::FastPath_AddAccessorProperty(
                                    this, prototype, dictionary, last_name, getter, setter,
                                )
                                .ToHandle_NameDictionary(&raw mut dictionary)
                                {
                                    return Tagged_Object::new_TaggedImpl_1_usize(
                                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                                getter = DirectHandle_JSFunction::new();
                                setter = DirectHandle_JSFunction::new();
                            }
                            if bailout {
                                fast_path = false;
                                JSReceiver::SetProperties(
                                    prototype.op_arrow().op_arrow().op_arrow(),
                                    Tagged_3308::new_NameDictionary(dictionary.op_deref()),
                                );
                                if !Self::InstallMethod(this, prototype, method, function) {
                                    return Tagged_Object::new_TaggedImpl_1_usize(
                                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                                continue;
                            }
                            if method.kind == PrototypesSetup_Method::kMethod {
                                if !Self::FastPath_AddDataProperty(
                                    this,
                                    prototype,
                                    dictionary,
                                    method.name,
                                    DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
                                )
                                .ToHandle_NameDictionary(&raw mut dictionary)
                                {
                                    return Tagged_Object::new_TaggedImpl_1_usize(
                                        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                                    );
                                }
                            } else if method.kind == PrototypesSetup_Method::kGetter {
                                getter = function;
                                last_name = method.name;
                            } else if method.kind == PrototypesSetup_Method::kSetter {
                                setter = function;
                                last_name = method.name;
                            }
                        } else if !Self::InstallMethod(this, prototype, method, function) {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                    }
                    // If we used the fast path, then the extended property dictionary
                    // hasn't been installed yet, and we may still have pending accessors.
                    if fast_path {
                        if !getter.is_null() || !setter.is_null() {
                            if !Self::FastPath_AddAccessorProperty(
                                this, prototype, dictionary, last_name, getter, setter,
                            )
                            .ToHandle_NameDictionary(&raw mut dictionary)
                            {
                                return Tagged_Object::new_TaggedImpl_1_usize(
                                    ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                                );
                            }
                        }
                        JSReceiver::SetProperties(
                            prototype.op_arrow().op_arrow().op_arrow(),
                            Tagged_3308::new_NameDictionary(dictionary.op_deref()),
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
                            Isolate::Throw(
                                Self::isolate(this),
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(Self::isolate(this)),
                                        message_template::kCalledOnNullOrUndefined,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                                            c"Object.setPrototypeOf".as_ptr(),
                                            allocation_type::kYoung,
                                        ),
                                    )
                                    .op_deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                        // Previous entries in the prototypes array may have been overwritten
                        // since we last saw them, so we cannot make any assumptions about them.
                        let parent: DirectHandle_Object = ((**(this as *const *const PrototypesSetup_vtable))
                            .PrototypeByIndex)(
                            this, parent_idx as u32
                        );
                        if !JSReceiver::SetPrototype(Self::isolate(this), prototype, parent, true, kThrowOnError)
                            .FromMaybe(&false)
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).exception().base.base.base,
                            );
                        }
                    } else if parent_idx != -1 {
                        Decoder::errorf_i32_u32_u32_i8_ptr_i32_u32_336(
                            this as *mut Decoder,
                            0,
                            c"invalid parentidx %d at data+%u".as_ptr(),
                            parent_idx,
                            parent_idx_offset,
                        );
                        break;
                    }
                    proto_index = proto_index.wrapping_add(1);
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
        if ((**(this as *const *const PrototypesSetup_vtable)).HasMoreFunctions)(this) {
            Decoder::error_i8_ptr(this as *mut Decoder, c"unconsumed functions".as_ptr());
        }
        if ((**(this as *const *const PrototypesSetup_vtable)).HasMorePrototypes)(this) {
            Decoder::error_i8_ptr(this as *mut Decoder, c"unconsumed prototypes".as_ptr());
        }
        if Decoder::more(this as *const Decoder) {
            Decoder::error_i8_ptr(this as *mut Decoder, c"unconsumed data".as_ptr());
        }
        if !Decoder::ok(this as *const Decoder) {
            let message = DirectHandle_String_::new_String_(
                Factory::NewStringFromUtf8(
                    Isolate::factory(Self::isolate(this)),
                    string::to_string_view(WasmError::message(Decoder::error(this as *const Decoder))),
                    allocation_type::kYoung,
                )
                .ToHandleChecked(),
            );
            let error =
                DirectHandle_JSObject::new_JSObject(Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                    Isolate::factory(Self::isolate(this)),
                    DirectHandle_JSFunction::new_JSFunction(Isolate::wasm_runtime_error_function(Self::isolate(this))),
                    message,
                    DirectHandle_Object::new(),
                ));
            return Isolate::Throw(
                Self::isolate(this),
                Tagged_Object::new_TaggedImpl_1_usize(error.op_deref().base.base),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
        )
    }

    #[inline]
    pub unsafe fn NextMethod(this: *mut Self, is_static: bool) -> PrototypesSetup_Method {
        let kind = Decoder::consume_u8(this as *mut Decoder, c"kind".as_ptr());
        if kind > 2 {
            Decoder::errorf_u8_u32(
                this as *mut Decoder,
                0,
                c"invalid method kind %u at data+%u".as_ptr(),
                kind,
                Decoder::pc_offset(this as *const Decoder).wrapping_sub(1),
            );
            return PrototypesSetup_Method { kind: 0, is_static: false, name: Vector_const_u8::new() };
        }
        let name_length = Decoder::consume_u32v(this as *mut Decoder, c"name length".as_ptr());
        if !Decoder::ok(this as *const Decoder) {
            return PrototypesSetup_Method { kind: 0, is_static: false, name: Vector_const_u8::new() };
        }
        let name_start = Decoder::pc(this as *const Decoder);
        Decoder::consume_bytes(this as *mut Decoder, name_length, c"skip".as_ptr());
        if !Decoder::ok(this as *const Decoder) {
            return PrototypesSetup_Method { kind: 0, is_static: false, name: Vector_const_u8::new() };
        }
        PrototypesSetup_Method { kind, is_static, name: Vector_const_u8::new_u8_ptr(name_start, name_length as usize) }
    }

    #[inline]
    pub unsafe fn NextFunction(this: *mut Self) -> MaybeDirectHandle_JSFunction {
        let maybe_func: DirectHandle_Object =
            ((**(this as *const *const PrototypesSetup_vtable)).NextFunctionInternal)(this);
        if maybe_func.is_null() {
            ThrowWasmError(
                (*this).isolate_,
                message_template::kWasmTrapArrayOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
            return MaybeDirectHandle_JSFunction::new();
        }
        // TODO(jkummerow): Can we tighten the spec to require non-nullable arrays?
        if IsWasmNull(maybe_func.op_deref()) {
            ThrowWasmError(
                (*this).isolate_,
                message_template::kWasmTrapNullFunc,
                initializer_list_DirectHandle_Object::new(),
            );
            return MaybeDirectHandle_JSFunction::new();
        }
        let funcref = Cast_WasmFuncRef_Object_DirectHandle(maybe_func, SourceLocation::CurrentIfDebug());
        let internal_function = DirectHandle_WasmInternalFunction::new(
            WasmFuncRef::internal(
                funcref.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            ),
            (*this).isolate_,
        );
        MaybeDirectHandle_JSFunction::new_JSFunction_DirectHandle_JSFunction(Cast_JSFunction_af38(
            WasmInternalFunction::GetOrCreateExternal(internal_function),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn NextPrototype(this: *mut Self, value_was_null: *mut bool) -> MaybeDirectHandle_JSReceiver {
        let maybe_proto: DirectHandle_Object =
            ((**(this as *const *const PrototypesSetup_vtable)).NextPrototypeInternal)(this);
        if maybe_proto.is_null() {
            ThrowWasmError(
                (*this).isolate_,
                message_template::kWasmTrapArrayOutOfBounds,
                initializer_list_DirectHandle_Object::new(),
            );
            return MaybeDirectHandle_JSReceiver::new();
        }
        if IsHeapObject(maybe_proto.op_deref()) {
            let heap_proto = Cast_HeapObject_Object_DirectHandle(maybe_proto, SourceLocation::CurrentIfDebug());
            if IsJSObject_Tagged_HeapObject(heap_proto.op_deref()) {
                let proto = Cast_JSObject_HeapObject_DirectHandle(heap_proto, SourceLocation::CurrentIfDebug());
                if !Map::is_prototype_map(
                    HeapObject::map(&raw const (*proto.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                ) {
                    // Important for correctness: switch to a non-shared map before
                    // installing a constructor or methods.
                    // Important for performance: switch to dictionary mode.
                    JSObject::OptimizeAsPrototype(proto, true);
                }
                return MaybeDirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(proto);
            }
            if IsJSReceiver_Tagged_HeapObject(heap_proto.op_deref()) {
                return MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(Cast_JSReceiver_1f51(
                    heap_proto,
                    SourceLocation::CurrentIfDebug(),
                ));
            }
            if IsNull_Tagged_HeapObject(heap_proto.op_deref()) {
                *value_was_null = true;
                return MaybeDirectHandle_JSReceiver::new();
            }
        }
        Isolate::Throw(
            (*this).isolate_,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory((*this).isolate_),
                    message_template::kProtoObjectOrNull,
                    maybe_proto,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle_JSReceiver::new()
    }

    // Adding multiple properties is more efficient when the prototype
    // object is in dictionary mode. ICs will transition it back to
    // "fast" (but slow to modify) properties.
    #[inline]
    pub unsafe fn ToDictionaryMode(this: *mut Self, object: DirectHandle_JSObject, num_properties: i32) {
        if !JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            return;
        }
        if IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base) {
            return;
        }
        JSObject::NormalizeProperties(
            (*this).isolate_,
            Cast_JSObject_JSObject_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            KEEP_INOBJECT_PROPERTIES,
            num_properties,
            c"Wasm prototype setup".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn InstallMethod(
        this: *mut Self,
        receiver: DirectHandle_JSReceiver,
        method: PrototypesSetup_Method,
        function: DirectHandle_JSFunction,
    ) -> bool {
        let mut name = DirectHandle_String_::new();
        if !Self::ReadUtf8String(this, method.name).To_String_(&raw mut name) {
            return false;
        }
        let mut prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut prop, false);
        PropertyDescriptor::set_configurable(&raw mut prop, true);
        if method.kind == PrototypesSetup_Method::kMethod {
            PropertyDescriptor::set_writable(&raw mut prop, true);
            PropertyDescriptor::set_value(
                &raw mut prop,
                DirectHandle_JSAny::new_JSFunction_DirectHandle_JSFunction(function),
            );
        } else if method.kind == PrototypesSetup_Method::kGetter {
            PropertyDescriptor::set_get(&raw mut prop, DirectHandle_e0a8::new_JSFunction(function));
        } else if method.kind == PrototypesSetup_Method::kSetter {
            PropertyDescriptor::set_set(&raw mut prop, DirectHandle_e0a8::new_JSFunction(function));
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        JSReceiver::DefineOwnProperty(
            (*this).isolate_,
            receiver,
            DirectHandle_Object::new_String__DirectHandle_String_(name),
            &raw mut prop,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .FromMaybe(&false)
    }

    // Returns the wrapped constructor on success.
    #[inline]
    pub unsafe fn InstallConstructor(
        this: *mut Self,
        prototype: DirectHandle_JSReceiver,
        wasm_function: DirectHandle_JSFunction,
        name_vec: Vector_const_u8,
        all_constructors: DirectHandle_Object,
    ) -> DirectHandle_JSFunction {
        let mut name = DirectHandle_String_::new();
        if !Self::ReadUtf8String(this, name_vec).To_String_(&raw mut name) {
            return DirectHandle_JSFunction::new();
        }
        if !IsJSReceiver(all_constructors.op_deref()) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_71f0(
                        Isolate::factory((*this).isolate_),
                        message_template::kNonObjectPropertyStoreWithProperty,
                        all_constructors,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return DirectHandle_JSFunction::new();
        }
        let context = Factory::NewBuiltinContext(
            Isolate::factory((*this).isolate_),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
            kConstructorFunctionContextLength,
        );
        Context::SetNoCell(
            context.op_arrow().op_arrow().op_arrow(),
            kConstructorFunctionContextSlot,
            Tagged_Object::new_TaggedImpl_1_usize(wasm_function.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        let code: Builtin = builtin::WasmConstructorWrapper;
        let length = JSFunction::length(wasm_function.op_arrow().op_arrow().op_arrow());
        let sfi = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
            Isolate::factory((*this).isolate_),
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(name),
            code,
            length as i32,
            kDontAdapt,
            function_kind::kNormalFunction,
        ));
        SharedFunctionInfo::set_native(sfi.op_arrow().op_arrow().op_arrow(), true);
        SharedFunctionInfo::set_language_mode(sfi.op_arrow().op_arrow().op_arrow(), language_mode::kStrict);
        let constructor: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(&raw mut t_1, (*this).isolate_, sfi, context);
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_map(
                    &raw mut t_1,
                    DirectHandle_Map::new_Map(Isolate::function_with_readonly_prototype_map((*this).isolate_)),
                ),
            ))
        };
        JSFunction::set_prototype_or_initial_map(
            constructor.op_arrow().op_arrow().op_arrow(),
            Tagged_5e7b::new_JSReceiver(prototype.op_deref()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        let mut constructor_prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut constructor_prop, false);
        PropertyDescriptor::set_configurable(&raw mut constructor_prop, true);
        PropertyDescriptor::set_writable(&raw mut constructor_prop, true);
        PropertyDescriptor::set_value(
            &raw mut constructor_prop,
            DirectHandle_JSAny::new_JSFunction_DirectHandle_JSFunction(constructor),
        );
        if !JSReceiver::DefineOwnProperty(
            (*this).isolate_,
            prototype,
            DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::constructor_string(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory)),
            &raw mut constructor_prop,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .FromMaybe(&false)
        {
            return DirectHandle_JSFunction::new();
        }
        let mut prop = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut prop, true);
        PropertyDescriptor::set_configurable(&raw mut prop, true);
        PropertyDescriptor::set_writable(&raw mut prop, true);
        PropertyDescriptor::set_value(
            &raw mut prop,
            DirectHandle_JSAny::new_JSFunction_DirectHandle_JSFunction(constructor),
        );
        if !JSReceiver::DefineOwnProperty(
            (*this).isolate_,
            Cast_JSReceiver_Object_DirectHandle(all_constructors, SourceLocation::CurrentIfDebug()),
            DirectHandle_Object::new_String__DirectHandle_String_(name),
            &raw mut prop,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .FromMaybe(&false)
        {
            return DirectHandle_JSFunction::new();
        }
        constructor
    }

    #[inline]
    pub unsafe fn MayBeArrayIndex(this: *mut Self, name: Vector_const_u8) -> bool {
        // The fast path can't handle elements (i.e. names that are string
        // representations of array indices). To save time, we approximate
        // detection of such names by only looking at the first character.
        if name.size() == 0 {
            return false;
        }
        let first = *name.at(0) as i8;
        first >= b'0' as i8 && first <= b'9' as i8
    }

    // This is not fully generic: it doesn't need to handle overwriting arbitrary
    // properties, only those that the same fast path put there before.
    #[inline]
    pub unsafe fn FastPath_AddDataProperty(
        this: *mut Self,
        receiver: DirectHandle_JSReceiver,
        mut property_dictionary: DirectHandle_NameDictionary,
        name_vec: Vector_const_u8,
        value: DirectHandle_Object,
    ) -> MaybeDirectHandle_NameDictionary {
        let mut name = DirectHandle_String_::new();
        if !Self::ReadUtf8String(this, name_vec).To_String_(&raw mut name) {
            return MaybeDirectHandle_NameDictionary::new();
        }
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_ENUM,
            property_cell_type::kConstant,
            0,
        );
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
            (*this).isolate_,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        );
        if entry.is_found() {
            // This isn't expected to happen in practice, so from a performance
            // perspective it'd be fine to just bail out of the fast path; but the
            // code ends up being simpler if we just handle this and carry on.
            let old_details = Dictionary_NameDictionary_67b6::DetailsAt(
                &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            );
            details = details.set_index(old_details.dictionary_index());
            details = details.set_cell_type(property_cell_type::kMutable);
            Dictionary_NameDictionary_67b6::DetailsAtPut(
                &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
                details,
            );
            Dictionary_NameDictionary_67b6::ValueAtPut(
                &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
                value.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle_NameDictionary::new_NameDictionary(property_dictionary);
        }
        if !BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
            (*this).isolate_,
            property_dictionary,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandle_NameDictionary(&raw mut property_dictionary)
        {
            return MaybeDirectHandle_NameDictionary::new();
        }
        LookupIterator::UpdateProtector_Isolate_ptr(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value),
            MaybeDirectHandle_Object::new(),
        );
        if Name::IsInteresting(name.op_arrow().op_arrow().op_arrow() as *mut Name, (*this).isolate_) {
            NameDictionary::set_may_have_interesting_properties(
                property_dictionary.op_arrow().op_arrow().op_arrow(),
                true,
            );
        }
        MaybeDirectHandle_NameDictionary::new_NameDictionary(property_dictionary)
    }

    // This is not fully generic: it doesn't need to handle overwriting arbitrary
    // properties, only those that the same fast path put there before.
    #[inline]
    pub unsafe fn FastPath_AddAccessorProperty(
        this: *mut Self,
        receiver: DirectHandle_JSReceiver,
        mut property_dictionary: DirectHandle_NameDictionary,
        name_vec: Vector_const_u8,
        getter: DirectHandle_JSFunction,
        setter: DirectHandle_JSFunction,
    ) -> MaybeDirectHandle_NameDictionary {
        let mut name = DirectHandle_String_::new();
        if !Self::ReadUtf8String(this, name_vec).To_String_(&raw mut name) {
            return MaybeDirectHandle_NameDictionary::new();
        }
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            DONT_ENUM,
            property_cell_type::kMutable,
            0,
        );
        let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(Isolate::factory(
            (*this).isolate_,
        )
            as *mut FactoryBase_Factory));
        if !getter.is_null() {
            AccessorPair::set_getter(
                pair.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(getter.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        if !setter.is_null() {
            AccessorPair::set_setter(
                pair.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(setter.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
            &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
            (*this).isolate_,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        );
        if entry.is_found() {
            // This isn't expected to happen in practice, so from a performance
            // perspective it'd be fine to just bail out of the fast path; but the
            // code ends up being simpler if we just handle this and carry on.
            let old_details = Dictionary_NameDictionary_67b6::DetailsAt(
                &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
            );
            details = details.set_index(old_details.dictionary_index());
            // When setting only one accessor, keep the other if it's already present.
            if getter.is_null() || setter.is_null() {
                let old_value = Dictionary_NameDictionary_67b6::ValueAt(
                    &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    entry,
                );
                if IsAccessorPair(old_value) {
                    let old_pair = Cast_AccessorPair_Object_Tagged(old_value, SourceLocation::CurrentIfDebug());
                    if getter.is_null() && !IsNull(AccessorPair::getter(old_pair.op_arrow())) {
                        AccessorPair::set_getter(
                            pair.op_arrow().op_arrow().op_arrow(),
                            AccessorPair::getter(old_pair.op_arrow()),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                    if setter.is_null() && !IsNull(AccessorPair::setter(old_pair.op_arrow())) {
                        AccessorPair::set_setter(
                            pair.op_arrow().op_arrow().op_arrow(),
                            AccessorPair::setter(old_pair.op_arrow()),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            Dictionary_NameDictionary_67b6::DetailsAtPut(
                &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
                details,
            );
            Dictionary_NameDictionary_67b6::ValueAtPut(
                &raw mut (*property_dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                entry,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle_NameDictionary::new_NameDictionary(property_dictionary);
        }
        if !BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
            (*this).isolate_,
            property_dictionary,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_AccessorPair(pair),
            details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .ToHandle_NameDictionary(&raw mut property_dictionary)
        {
            return MaybeDirectHandle_NameDictionary::new();
        }
        LookupIterator::UpdateProtector_Isolate_ptr(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            MaybeDirectHandle_Object::new_AccessorPair(pair),
            MaybeDirectHandle_Object::new(),
        );
        if Name::IsInteresting(name.op_arrow().op_arrow().op_arrow() as *mut Name, (*this).isolate_) {
            NameDictionary::set_may_have_interesting_properties(
                property_dictionary.op_arrow().op_arrow().op_arrow(),
                true,
            );
        }
        MaybeDirectHandle_NameDictionary::new_NameDictionary(property_dictionary)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn method_wrapper(this: *mut Self) -> DirectHandle_SharedFunctionInfo { (*this).method_wrapper_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup_Arrays {
    pub base: PrototypesSetup,
    pub prototypes_: DirectHandle_WasmArray,
    pub functions_: DirectHandle_WasmArray,
    pub prototype_index_: u32,
    pub function_index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup_Arrays_vtable {
    pub destroy: unsafe fn(*mut PrototypesSetup_Arrays),
    pub delete: unsafe fn(*mut PrototypesSetup_Arrays),
    pub onFirstError: unsafe fn(*mut PrototypesSetup_Arrays),
    pub NextFunctionInternal: unsafe fn(*mut PrototypesSetup_Arrays) -> DirectHandle_Object,
    pub HasMoreFunctions: unsafe fn(*mut PrototypesSetup_Arrays) -> bool,
    pub NextPrototypeInternal: unsafe fn(*mut PrototypesSetup_Arrays) -> DirectHandle_Object,
    pub HasMorePrototypes: unsafe fn(*mut PrototypesSetup_Arrays) -> bool,
    pub PrototypeByIndex: unsafe fn(*mut PrototypesSetup_Arrays, u32) -> DirectHandle_Object,
}

impl rt::Destroy for PrototypesSetup_Arrays {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypesSetup_Arrays) { PrototypesSetup_Arrays::dtor(this) }
}

pub static PrototypesSetup_Arrays_VTABLE: rt::Const<(rt::VTable<PrototypesSetup_Arrays_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrototypesSetup_Arrays_vtable {
            destroy: PrototypesSetup_Arrays::dtor,
            delete: |p0| unsafe {
                PrototypesSetup_Arrays::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
            NextFunctionInternal: PrototypesSetup_Arrays::NextFunctionInternal,
            HasMoreFunctions: PrototypesSetup_Arrays::HasMoreFunctions,
            NextPrototypeInternal: PrototypesSetup_Arrays::NextPrototypeInternal,
            HasMorePrototypes: PrototypesSetup_Arrays::HasMorePrototypes,
            PrototypeByIndex: PrototypesSetup_Arrays::PrototypeByIndex,
        },
    },));

impl PrototypesSetup_Arrays {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrototypesSetup::dtor(this as *mut PrototypesSetup); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        data: Vector_const_u8,
        prototypes: DirectHandle_WasmArray,
        functions: DirectHandle_WasmArray,
    ) {
        PrototypesSetup::ctor(this as *mut PrototypesSetup, isolate, data);
        (*this).base.base.vptr = &raw const PrototypesSetup_Arrays_VTABLE.0.0.slots as *const rt::Table;
        (*this).prototypes_ = prototypes;
        (*this).functions_ = functions;
        (*this).prototype_index_ = 0;
        (*this).function_index_ = 0;
    }

    #[inline]
    pub unsafe fn NextFunctionInternal(this: *mut Self) -> DirectHandle_Object {
        if (*this).function_index_ >= WasmArray::length((*this).functions_.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_Object::new();
        }
        WasmArray::GetElement_Isolate_ptr(PrototypesSetup::isolate(this as *mut PrototypesSetup), (*this).functions_, {
            let v_1 = (*this).function_index_;
            (*this).function_index_ = v_1.wrapping_add(1);
            v_1
        })
    }

    #[inline]
    pub unsafe fn HasMoreFunctions(this: *mut Self) -> bool {
        (*this).function_index_ < WasmArray::length((*this).functions_.op_arrow().op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn NextPrototypeInternal(this: *mut Self) -> DirectHandle_Object {
        if (*this).prototype_index_ >= WasmArray::length((*this).prototypes_.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_Object::new();
        }
        WasmArray::GetElement_Isolate_ptr(
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
            (*this).prototypes_,
            {
                let v_1 = (*this).prototype_index_;
                (*this).prototype_index_ = v_1.wrapping_add(1);
                v_1
            },
        )
    }

    #[inline]
    pub unsafe fn HasMorePrototypes(this: *mut Self) -> bool {
        (*this).prototype_index_ < WasmArray::length((*this).prototypes_.op_arrow().op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn PrototypeByIndex(this: *mut Self, index: u32) -> DirectHandle_Object {
        WasmArray::GetElement_Isolate_ptr(
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
            (*this).prototypes_,
            index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup_Sections {
    pub base: PrototypesSetup,
    pub prototypes_: DirectHandle_FixedArray,
    pub functions_: DirectHandle_FixedArray,
    pub prototype_start_index_: u32,
    pub prototype_index_: u32,
    pub prototypes_end_: u32,
    pub function_index_: u32,
    pub functions_end_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypesSetup_Sections_vtable {
    pub destroy: unsafe fn(*mut PrototypesSetup_Sections),
    pub delete: unsafe fn(*mut PrototypesSetup_Sections),
    pub onFirstError: unsafe fn(*mut PrototypesSetup_Sections),
    pub NextFunctionInternal: unsafe fn(*mut PrototypesSetup_Sections) -> DirectHandle_Object,
    pub HasMoreFunctions: unsafe fn(*mut PrototypesSetup_Sections) -> bool,
    pub NextPrototypeInternal: unsafe fn(*mut PrototypesSetup_Sections) -> DirectHandle_Object,
    pub HasMorePrototypes: unsafe fn(*mut PrototypesSetup_Sections) -> bool,
    pub PrototypeByIndex: unsafe fn(*mut PrototypesSetup_Sections, u32) -> DirectHandle_Object,
}

impl rt::Destroy for PrototypesSetup_Sections {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypesSetup_Sections) { PrototypesSetup_Sections::dtor(this) }
}

pub static PrototypesSetup_Sections_VTABLE: rt::Const<(rt::VTable<PrototypesSetup_Sections_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrototypesSetup_Sections_vtable {
            destroy: PrototypesSetup_Sections::dtor,
            delete: |p0| unsafe {
                PrototypesSetup_Sections::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
            NextFunctionInternal: PrototypesSetup_Sections::NextFunctionInternal,
            HasMoreFunctions: PrototypesSetup_Sections::HasMoreFunctions,
            NextPrototypeInternal: PrototypesSetup_Sections::NextPrototypeInternal,
            HasMorePrototypes: PrototypesSetup_Sections::HasMorePrototypes,
            PrototypeByIndex: PrototypesSetup_Sections::PrototypeByIndex,
        },
    },));

impl PrototypesSetup_Sections {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrototypesSetup::dtor(this as *mut PrototypesSetup); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        data: Vector_const_u8,
        prototypes: DirectHandle_FixedArray,
        prototypes_start_index: u32,
        prototypes_length: u32,
        functions: DirectHandle_FixedArray,
        functions_start_index: u32,
        functions_length: u32,
    ) {
        PrototypesSetup::ctor(this as *mut PrototypesSetup, isolate, data);
        (*this).base.base.vptr = &raw const PrototypesSetup_Sections_VTABLE.0.0.slots as *const rt::Table;
        (*this).prototypes_ = prototypes;
        (*this).functions_ = functions;
        (*this).prototype_start_index_ = prototypes_start_index;
        (*this).prototype_index_ = prototypes_start_index;
        (*this).prototypes_end_ = prototypes_start_index.wrapping_add(prototypes_length);
        (*this).function_index_ = functions_start_index;
        (*this).functions_end_ = functions_start_index.wrapping_add(functions_length);
    }

    #[inline]
    pub unsafe fn NextFunctionInternal(this: *mut Self) -> DirectHandle_Object {
        if (*this).function_index_ >= (*this).functions_end_ {
            return DirectHandle_Object::new();
        }
        direct_handle_Object(
            TaggedArrayBase_FixedArray_Object::get(
                (*this).functions_.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                {
                    let v_1 = (*this).function_index_;
                    (*this).function_index_ = v_1.wrapping_add(1);
                    v_1
                },
            ),
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
        )
    }

    #[inline]
    pub unsafe fn HasMoreFunctions(this: *mut Self) -> bool { (*this).function_index_ < (*this).functions_end_ }

    #[inline]
    pub unsafe fn NextPrototypeInternal(this: *mut Self) -> DirectHandle_Object {
        if (*this).prototype_index_ >= (*this).prototypes_end_ {
            return DirectHandle_Object::new();
        }
        direct_handle_Object(
            TaggedArrayBase_FixedArray_Object::get(
                (*this).prototypes_.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                {
                    let v_1 = (*this).prototype_index_;
                    (*this).prototype_index_ = v_1.wrapping_add(1);
                    v_1
                },
            ),
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
        )
    }

    #[inline]
    pub unsafe fn HasMorePrototypes(this: *mut Self) -> bool { (*this).prototype_index_ < (*this).prototypes_end_ }

    #[inline]
    pub unsafe fn PrototypeByIndex(this: *mut Self, mut index: u32) -> DirectHandle_Object {
        index = index.wrapping_add((*this).prototype_start_index_);
        direct_handle_Object(
            TaggedArrayBase_FixedArray_Object::get(
                (*this).prototypes_.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index,
            ),
            PrototypesSetup::isolate(this as *mut PrototypesSetup),
        )
    }
}

pub unsafe fn GetElementSegment(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmTrustedInstanceData,
    segment_index: u32,
) -> MaybeDirectHandle_FixedArray {
    let segment_raw = TaggedArrayBase_FixedArray_Object::get(
        WasmTrustedInstanceData::element_segments(instance.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *const TaggedArrayBase_FixedArray_Object,
        segment_index,
    );
    if IsFixedArray(segment_raw) {
        return MaybeDirectHandle_FixedArray::new_Tagged_FixedArray(
            Cast_FixedArray_Object_Tagged(segment_raw, SourceLocation::CurrentIfDebug()),
            isolate,
        );
    }
    let mut opt_error = InitializeElementSegment(isolate, instance, segment_index, kPrecreateExternal);
    if opt_error.base.base.base.base.base.has_value() {
        ThrowWasmError(
            isolate,
            *optional_MessageTemplate::value(&raw mut opt_error),
            initializer_list_DirectHandle_Object::new(),
        );
        return MaybeDirectHandle_FixedArray::new();
    }
    MaybeDirectHandle_FixedArray::new_Tagged_FixedArray(
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::element_segments(instance.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                segment_index,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    )
}

// Returns the canonical rtt map at `index`, or an arbitrary non-map value if
// the weak slot is cleared or was never set.
pub unsafe fn CanonicalRttMap(isolate: *mut Isolate, index: u32) -> Tagged_Object {
    // Slots hold a weak Map, undefined, or a cleared reference; never a Smi.
    Tagged_Object::new_TaggedImpl_1_usize(
        MakeStrong_HeapObjectReference(Cast_925b(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Heap::wasm_canonical_rtts(Isolate::heap(isolate)).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                index,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
        .base,
    )
}

pub unsafe fn Runtime_WasmConfigureAllPrototypes(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmConfigureAllPrototypes(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmConfigureAllPrototypes(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let illegal_cast: MessageTemplate = message_template::kWasmTrapIllegalCast;
    if !IsWasmArray(RuntimeArguments::op_index(&raw const args.base, 0)) {
        return ThrowWasmError(isolate, illegal_cast, initializer_list_DirectHandle_Object::new());
    }
    if !IsWasmArray(RuntimeArguments::op_index(&raw const args.base, 1)) {
        return ThrowWasmError(isolate, illegal_cast, initializer_list_DirectHandle_Object::new());
    }
    if !IsWasmArray(RuntimeArguments::op_index(&raw const args.base, 2)) {
        return ThrowWasmError(isolate, illegal_cast, initializer_list_DirectHandle_Object::new());
    }
    let prototypes = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let functions = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let data = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 2),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let constructors = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 3),
        isolate,
    );
    let expected_prototypes_map =
        CanonicalRttMap(isolate, TypeCanonicalizer::kPredefinedArrayExternRefIndex.base.index);
    let expected_functions_map = CanonicalRttMap(isolate, TypeCanonicalizer::kPredefinedArrayFuncRefIndex.base.index);
    let expected_data_map = CanonicalRttMap(isolate, TypeCanonicalizer::kPredefinedArrayI8Index.base.index);
    if HeapObject::map(&raw const (*prototypes.op_arrow().op_arrow().op_arrow()).base.base.base)
        .base
        .base
        .op_ne_1_usize(expected_prototypes_map.base)
        || HeapObject::map(&raw const (*functions.op_arrow().op_arrow().op_arrow()).base.base.base)
            .base
            .base
            .op_ne_1_usize(expected_functions_map.base)
        || HeapObject::map(&raw const (*data.op_arrow().op_arrow().op_arrow()).base.base.base)
            .base
            .base
            .op_ne_1_usize(expected_data_map.base)
    {
        return ThrowWasmError(isolate, illegal_cast, initializer_list_DirectHandle_Object::new());
    }
    // Arrays on the heap can move on GC, so we create an immovable copy of
    // the data we'll need to decode.
    let length = WasmArray::length(data.op_arrow().op_arrow().op_arrow());
    let mut immovable_data = UniqueArray_u8::new();
    let _immovable_data = rt::guard(&raw mut immovable_data);
    if length != 0 {
        {
            rt::temp!(t_1, UniqueArray_u8);
            UniqueCopyOf_u8(
                t_1.p(),
                WasmArray::ElementAddress(data.op_arrow().op_arrow().op_arrow(), 0) as *const u8,
                length as usize,
            );
            UniqueArray_u8::op_assign_u8(&raw mut immovable_data, t_1.live())
        };
    }
    let mut decoder = rt::room!(PrototypesSetup_Arrays);
    PrototypesSetup_Arrays::ctor(
        &raw mut decoder,
        isolate,
        Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(&raw const immovable_data)),
        prototypes,
        functions,
    );
    let _decoder = rt::guard(&raw mut decoder);
    PrototypesSetup::SetupPrototypes(&raw mut decoder.base, constructors)
}

pub unsafe fn Runtime_WasmConfigureAllPrototypesOpt(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmConfigureAllPrototypesOpt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmConfigureAllPrototypesOpt(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack_buffer = RuntimeArguments::op_index(&raw const args.base, 0).base.ptr() as *mut u32;
    let constructors = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RuntimeArguments::op_index(&raw const args.base, 1),
        isolate,
    );
    let instance = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 2), SourceLocation::CurrentIfDebug()),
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
    let mut prototypes_segment = DirectHandle_FixedArray::new();
    if !GetElementSegment(isolate, instance, prototypes_segment_index).ToHandle_FixedArray(&raw mut prototypes_segment)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !IsInBounds_usize(
        prototypes_start as usize,
        prototypes_length as usize,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*prototypes_segment.op_arrow().op_arrow().op_arrow()).base.base,
        )) as usize,
    ) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapElementSegmentOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let mut functions_segment = DirectHandle_FixedArray::new();
    if !GetElementSegment(isolate, instance, functions_segment_index).ToHandle_FixedArray(&raw mut functions_segment) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !IsInBounds_usize(
        functions_start as usize,
        functions_length as usize,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*functions_segment.op_arrow().op_arrow().op_arrow()).base.base,
        )) as usize,
    ) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapElementSegmentOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let segment_source = PodArrayBase_WireBytesRef_TrustedByteArray::get(
        WasmTrustedInstanceData::data_segments(instance.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
        data_segment_index,
    );
    if !IsInBounds_u32(data_start, data_length, segment_source.length()) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapDataSegmentOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let data: Vector_const_u8 =
        NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(instance.op_arrow().op_arrow().op_arrow()))
            .SubVector(
                segment_source.offset().wrapping_add(data_start) as usize,
                segment_source.offset().wrapping_add(data_start).wrapping_add(data_length) as usize,
            );
    let mut decoder = rt::room!(PrototypesSetup_Sections);
    PrototypesSetup_Sections::ctor(
        &raw mut decoder,
        isolate,
        data,
        prototypes_segment,
        prototypes_start,
        prototypes_length,
        functions_segment,
        functions_start,
        functions_length,
    );
    let _decoder = rt::guard(&raw mut decoder);
    PrototypesSetup::SetupPrototypes(&raw mut decoder.base, constructors)
}

pub unsafe fn Runtime_WasmCastToSpecialPrimitiveArray(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmCastToSpecialPrimitiveArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmCastToSpecialPrimitiveArray(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let shared = RuntimeArguments::smi_value_at(&raw const args.base, 2);
    if RuntimeArguments::op_index(&raw const args.base, 0)
        .base
        .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base)
    {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapNullDereference,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let illegal_cast: MessageTemplate = message_template::kWasmTrapIllegalCast;
    if !IsWasmArray(RuntimeArguments::op_index(&raw const args.base, 0)) {
        return ThrowWasmError(isolate, illegal_cast, initializer_list_DirectHandle_Object::new());
    }
    let obj = Cast_WasmArray_Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let expected: CanonicalTypeIndex = if bits == 8 {
        if shared != 0 {
            TypeCanonicalizer::kPredefinedArrayI8SharedIndex
        } else {
            TypeCanonicalizer::kPredefinedArrayI8Index
        }
    } else if shared != 0 {
        TypeCanonicalizer::kPredefinedArrayI16SharedIndex
    } else {
        TypeCanonicalizer::kPredefinedArrayI16Index
    };
    let expected_map = CanonicalRttMap(isolate, expected.base.index);
    // If the expected_map has been cleared or never even created, then there's
    // no chance of a match anyway.
    if HeapObject::map(&raw const (*obj.op_arrow()).base.base.base).base.base.op_ne_1_usize(expected_map.base) {
        return ThrowWasmError(isolate, illegal_cast, initializer_list_DirectHandle_Object::new());
    }
    Tagged_Object::new_TaggedImpl_1_usize(obj.base.base)
}

pub unsafe fn Runtime_WasmStringNewWtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringNewWtf8(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringNewWtf8(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let memory = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let config = UnicodeConfig::new(RuntimeArguments::positive_smi_value_at(&raw const args.base, 2));
    let offset_double = RuntimeArguments::number_value_at(&raw const args.base, 3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 4));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.op_arrow(), memory);
    if !IsInBounds_usize(offset, size as usize, mem_size) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapMemOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let bytes = Vector_const_u8::new_u8_ptr(
        WasmTrustedInstanceData::memory_base(trusted_instance_data.op_arrow(), memory).add(offset),
        size as usize,
    );
    let result_string = MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
        Factory::NewStringFromUtf8_Vector_const_u8_UnicodeConfig_AllocationType(
            Isolate::factory(isolate),
            bytes,
            config,
            allocation_type::kYoung,
        ),
    );
    if config.variant() == utf8_variant::kUtf8NoTrap {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_try instruction should return null.
        if result_string.is_null() && !Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::wasm_null(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                    .op_deref()
                    .base
                    .base,
            );
        }
    }
    let mut result = DirectHandle_Object::new();
    if !result_string.ToHandle_Object(&raw mut result) {
        let exception = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_Object_Tagged(Isolate::exception(isolate), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let uncatchable = DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            uncatchable,
            LookupIterator::OWN,
        );
        if !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)) {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                exception,
                uncatchable,
                DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                NONE,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_WasmStringNewWtf8Array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringNewWtf8Array(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringNewWtf8Array(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let config = UnicodeConfig::new(RuntimeArguments::positive_smi_value_at(&raw const args.base, 0));
    let array = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 2));
    let end = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 3));
    let result_string =
        Factory::NewStringFromUtf8_DirectHandle_WasmArray(Isolate::factory(isolate), array, start, end, config);
    if config.variant() == utf8_variant::kUtf8NoTrap {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_array_try instruction should return null.
        if result_string.is_null() && !Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::wasm_null(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                    .op_deref()
                    .base
                    .base,
            );
        }
    }
    let mut result = DirectHandle_Object::new();
    if !result_string.ToHandle_Object(&raw mut result) {
        let exception = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_Object_Tagged(Isolate::exception(isolate), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let uncatchable = DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            uncatchable,
            LookupIterator::OWN,
        );
        if !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)) {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                exception,
                uncatchable,
                DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                NONE,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_WasmStringNewWtf16(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringNewWtf16(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringNewWtf16(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let memory = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let offset_double = RuntimeArguments::number_value_at(&raw const args.base, 2);
    let offset: usize = rt::f64_to_usize(offset_double);
    let size_in_codeunits = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 3));
    let config = UnicodeConfig::new(RuntimeArguments::positive_smi_value_at(&raw const args.base, 4));
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.op_arrow(), memory);
    if size_in_codeunits > kMaxUInt32 / 2
        || !IsInBounds_usize(offset, size_in_codeunits.wrapping_mul(2) as usize, mem_size)
    {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapMemOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    if (offset & 1) != 0 {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapUnalignedAccess,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let bytes = WasmTrustedInstanceData::memory_base(trusted_instance_data.op_arrow(), memory).add(offset) as *const u8;
    let codeunits = bytes as *const u16;
    let mut result = DirectHandle_Object::new();
    if !Factory::NewStringFromTwoByteLittleEndian(
        Isolate::factory(isolate),
        Vector_const_u16::new_u16_ptr(codeunits, size_in_codeunits as usize),
        config,
    )
    .ToHandle_Object(&raw mut result)
    {
        let exception = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_Object_Tagged(Isolate::exception(isolate), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let uncatchable = DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            uncatchable,
            LookupIterator::OWN,
        );
        if !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)) {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                exception,
                uncatchable,
                DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                NONE,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_WasmStringNewWtf16Array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringNewWtf16Array(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringNewWtf16Array(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 1));
    let end = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 2));
    let config = UnicodeConfig::new(RuntimeArguments::positive_smi_value_at(&raw const args.base, 3));
    let mut result = DirectHandle_Object::new();
    if !Factory::NewStringFromUtf16(Isolate::factory(isolate), array, start, end, config)
        .ToHandle_Object(&raw mut result)
    {
        let exception = DirectHandle_JSObject::new_Tagged_JSObject(
            Cast_JSObject_Object_Tagged(Isolate::exception(isolate), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let uncatchable = DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(exception),
            uncatchable,
            LookupIterator::OWN,
        );
        if !Maybe_bool::FromJust(&mut JSReceiver::HasProperty(&raw mut it)) {
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                exception,
                uncatchable,
                DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                NONE,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_WasmSubstring(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmSubstring(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmSubstring(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewCopiedSubstring(Isolate::factory(isolate), string, start, length).op_deref().base.base,
    )
}

pub unsafe fn Runtime_WasmSubstringShared(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmSubstringShared(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmSubstringShared(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewCopiedSubstringShared(Isolate::factory(isolate), string, start, length).op_deref().base.base,
    )
}

pub unsafe fn Runtime_WasmStringConst(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringConst(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringConst(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let literal: *const WasmStringRefLiteral = vector_WasmStringRefLiteral::op_index(
        &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow())).stringref_literals,
        index as usize,
    );
    let module_bytes =
        NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow()));
    let string_bytes: Vector_const_u8 =
        module_bytes.SubVector((*literal).source.offset() as usize, (*literal).source.end_offset() as usize);
    // TODO(12868): No need to re-validate WTF-8.  Also, result should be cached.
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
            Isolate::factory(isolate),
            string_bytes,
            utf8_variant::kWtf8,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_WasmStringNewSegmentWtf8(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringNewSegmentWtf8(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringNewSegmentWtf8(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let segment_index = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let offset = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 3);
    let variant = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4) as Utf8Variant;
    let segment_source = PodArrayBase_WireBytesRef_TrustedByteArray::get(
        WasmTrustedInstanceData::data_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
        segment_index,
    );
    if !IsInBounds_u32(offset, length, segment_source.length()) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapDataSegmentOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let source: Vector_const_u8 = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
        trusted_instance_data.op_arrow().op_arrow().op_arrow(),
    ))
    .SubVector(
        segment_source.offset().wrapping_add(offset) as usize,
        segment_source.offset().wrapping_add(offset).wrapping_add(length) as usize,
    );
    let result = MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
        Factory::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
            Isolate::factory(isolate),
            source,
            variant,
            allocation_type::kYoung,
        ),
    );
    if variant == utf8_variant::kUtf8NoTrap {
        // If the input was invalid, then the decoder has failed silently, and
        // the string.new_utf8_array_try instruction should return null.
        // Only instructions from the stringref proposal can set variant
        // kUtf8NoTrap, so WasmNull is appropriate here.
        if result.is_null() && !Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::wasm_null(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                    .op_deref()
                    .base
                    .base,
            );
        }
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !result.To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

// TODO(12868): Consider unifying with api.cc:String::Utf8Length.
pub unsafe fn MeasureWtf8_u8(wtf16: Vector_const_u8) -> u32 {
    let mut previous: i32 = Utf16::kNoPreviousCharacter;
    let mut length: u32 = 0;
    for i in 0..wtf16.size() {
        let current = *wtf16.op_index(i) as i32;
        length = length.wrapping_add(Utf8::Length(current as u32, previous));
        previous = current;
    }
    length
}

pub unsafe fn MeasureWtf8_u16(wtf16: Vector_const_u16) -> u32 {
    let mut previous: i32 = Utf16::kNoPreviousCharacter;
    let mut length: u32 = 0;
    for i in 0..wtf16.size() {
        let current = *wtf16.op_index(i) as i32;
        length = length.wrapping_add(Utf8::Length(current as u32, previous));
        previous = current;
    }
    length
}

pub unsafe fn MeasureWtf8(isolate: *mut Isolate, mut string: DirectHandle_String_) -> u32 {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const content) {
        MeasureWtf8_u8(String__FlatContent::ToOneByteVector(&raw const content))
    } else {
        MeasureWtf8_u16(String__FlatContent::ToUC16Vector(&raw const content))
    }
}

pub unsafe fn MaxEncodedSize(wtf16: Vector_const_u8) -> usize {
    wtf16.size().wrapping_mul(Utf8::kMax8BitCodeUnitSize as usize)
}

pub unsafe fn MaxEncodedSize_Vector_const_u16(wtf16: Vector_const_u16) -> usize {
    wtf16.size().wrapping_mul(Utf8::kMax16BitCodeUnitSize as usize)
}

pub unsafe fn HasUnpairedSurrogate(wtf16: Vector_const_u8) -> bool { false }

pub unsafe fn HasUnpairedSurrogate_Vector_const_u16(wtf16: Vector_const_u16) -> bool {
    Utf16::HasUnpairedSurrogate(wtf16.begin(), wtf16.size())
}

pub unsafe fn EncodeWtf8_u8(
    bytes: Vector_i8,
    offset: usize,
    wtf16: Vector_const_u8,
    variant: Utf8Variant,
    message: *mut MessageTemplate,
    out_of_bounds: MessageTemplate,
) -> i32 {
    // The first check is a quick estimate to decide whether the second check
    // is worth the computation.
    if !IsInBounds_usize(offset, MaxEncodedSize(wtf16), bytes.size())
        && !IsInBounds_usize(offset, MeasureWtf8_u8(wtf16) as usize, bytes.size())
    {
        *message = out_of_bounds;
        return -1;
    }
    let mut replace_invalid: bool = false;
    match variant {
        utf8_variant::kWtf8 => {}
        utf8_variant::kUtf8 => {
            if HasUnpairedSurrogate(wtf16) {
                *message = message_template::kWasmTrapStringIsolatedSurrogate;
                return -1;
            }
        }
        utf8_variant::kLossyUtf8 => {
            replace_invalid = true;
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    let write_null: bool = false;
    let result = Utf8::Encode_u8(
        wtf16,
        bytes.begin().add(offset),
        bytes.size().wrapping_sub(offset),
        write_null,
        replace_invalid,
    );
    result.bytes_written as i32
}

pub unsafe fn EncodeWtf8_u16(
    bytes: Vector_i8,
    offset: usize,
    wtf16: Vector_const_u16,
    variant: Utf8Variant,
    message: *mut MessageTemplate,
    out_of_bounds: MessageTemplate,
) -> i32 {
    // The first check is a quick estimate to decide whether the second check
    // is worth the computation.
    if !IsInBounds_usize(offset, MaxEncodedSize_Vector_const_u16(wtf16), bytes.size())
        && !IsInBounds_usize(offset, MeasureWtf8_u16(wtf16) as usize, bytes.size())
    {
        *message = out_of_bounds;
        return -1;
    }
    let mut replace_invalid: bool = false;
    match variant {
        utf8_variant::kWtf8 => {}
        utf8_variant::kUtf8 => {
            if HasUnpairedSurrogate_Vector_const_u16(wtf16) {
                *message = message_template::kWasmTrapStringIsolatedSurrogate;
                return -1;
            }
        }
        utf8_variant::kLossyUtf8 => {
            replace_invalid = true;
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    let write_null: bool = false;
    let result = Utf8::Encode_u16(
        wtf16,
        bytes.begin().add(offset),
        bytes.size().wrapping_sub(offset),
        write_null,
        replace_invalid,
    );
    result.bytes_written as i32
}

pub unsafe fn local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_d4cad(
    isolate: *mut Isolate,
    variant: Utf8Variant,
    mut string: DirectHandle_String_,
    get_writable_bytes: __RT_impl_Runtime_WasmStringEncodeWtf8_Lambda,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> Tagged_Object {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut message: MessageTemplate = 0;
    let mut written: i32 = 0;
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let dst = __RT_impl_Runtime_WasmStringEncodeWtf8_Lambda::call(&raw const get_writable_bytes, no_gc);
        written = if String__FlatContent::IsOneByte(&raw const content) {
            EncodeWtf8_u8(
                dst,
                offset,
                String__FlatContent::ToOneByteVector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        } else {
            EncodeWtf8_u16(
                dst,
                offset,
                String__FlatContent::ToUC16Vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        };
    }
    if written < 0 {
        return ThrowWasmError(isolate, message, initializer_list_DirectHandle_Object::new());
    }
    FactoryBase_Factory::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, written)
        .op_deref()
        .base
}

pub unsafe fn local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_c608c(
    isolate: *mut Isolate,
    variant: Utf8Variant,
    mut string: DirectHandle_String_,
    get_writable_bytes: WasmStringEncodeWtf8ArrayImpl_Lambda,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> Tagged_Object {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut message: MessageTemplate = 0;
    let mut written: i32 = 0;
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let dst = WasmStringEncodeWtf8ArrayImpl_Lambda::call(&raw const get_writable_bytes, no_gc);
        written = if String__FlatContent::IsOneByte(&raw const content) {
            EncodeWtf8_u8(
                dst,
                offset,
                String__FlatContent::ToOneByteVector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        } else {
            EncodeWtf8_u16(
                dst,
                offset,
                String__FlatContent::ToUC16Vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        };
    }
    if written < 0 {
        return ThrowWasmError(isolate, message, initializer_list_DirectHandle_Object::new());
    }
    FactoryBase_Factory::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, written)
        .op_deref()
        .base
}

pub unsafe fn local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_f5f04(
    isolate: *mut Isolate,
    variant: Utf8Variant,
    mut string: DirectHandle_String_,
    get_writable_bytes: __RT_impl_Runtime_WasmStringToUtf8Array_Lambda,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> Tagged_Object {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut message: MessageTemplate = 0;
    let mut written: i32 = 0;
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let dst = __RT_impl_Runtime_WasmStringToUtf8Array_Lambda::call(&raw const get_writable_bytes, no_gc);
        written = if String__FlatContent::IsOneByte(&raw const content) {
            EncodeWtf8_u8(
                dst,
                offset,
                String__FlatContent::ToOneByteVector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        } else {
            EncodeWtf8_u16(
                dst,
                offset,
                String__FlatContent::ToUC16Vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        };
    }
    if written < 0 {
        return ThrowWasmError(isolate, message, initializer_list_DirectHandle_Object::new());
    }
    FactoryBase_Factory::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, written)
        .op_deref()
        .base
}

pub unsafe fn local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_34e9c(
    isolate: *mut Isolate,
    variant: Utf8Variant,
    mut string: DirectHandle_String_,
    get_writable_bytes: __RT_impl_Runtime_WasmStringAsWtf8_Lambda,
    offset: usize,
    out_of_bounds_message: MessageTemplate,
) -> Tagged_Object {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut message: MessageTemplate = 0;
    let mut written: i32 = 0;
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let dst = __RT_impl_Runtime_WasmStringAsWtf8_Lambda::call(&raw const get_writable_bytes, no_gc);
        written = if String__FlatContent::IsOneByte(&raw const content) {
            EncodeWtf8_u8(
                dst,
                offset,
                String__FlatContent::ToOneByteVector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        } else {
            EncodeWtf8_u16(
                dst,
                offset,
                String__FlatContent::ToUC16Vector(&raw const content),
                variant,
                &raw mut message,
                out_of_bounds_message,
            )
        };
    }
    if written < 0 {
        return ThrowWasmError(isolate, message, initializer_list_DirectHandle_Object::new());
    }
    FactoryBase_Factory::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, written)
        .op_deref()
        .base
}

// Used for storing the name of a string-constants imports module off the heap.
// Defined here to be able to make use of the helper functions above.
pub unsafe fn ToUtf8Lossy(isolate: *mut Isolate, string: DirectHandle_String_, out: *mut string) {
    let utf8_length = MeasureWtf8(isolate, string);
    let no_gc = DisallowGarbageCollection::new();
    string::resize(out, utf8_length as usize);
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let error_cant_happen: *mut MessageTemplate = std::ptr::null_mut::<MessageTemplate>();
    let oob_cant_happen: MessageTemplate = message_template::kInvalid;
    if String__FlatContent::IsOneByte(&raw const content) {
        EncodeWtf8_u8(
            Vector_i8::new_i8_ptr(string::data(out), string::size(out)),
            0,
            String__FlatContent::ToOneByteVector(&raw const content),
            ToUtf8Lossy_variant,
            error_cant_happen,
            oob_cant_happen,
        );
    } else {
        EncodeWtf8_u16(
            Vector_i8::new_i8_ptr(string::data(out), string::size(out)),
            0,
            String__FlatContent::ToUC16Vector(&raw const content),
            ToUtf8Lossy_variant,
            error_cant_happen,
            oob_cant_happen,
        );
    }
}

pub const ToUtf8Lossy_variant: Utf8Variant = utf8_variant::kLossyUtf8;

pub unsafe fn Runtime_WasmStringMeasureUtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringMeasureUtf8(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringMeasureUtf8(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut length: u32 = 0;
    {
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const content) {
            length = MeasureWtf8_u8(String__FlatContent::ToOneByteVector(&raw const content));
        } else {
            let code_units = String__FlatContent::ToUC16Vector(&raw const content);
            if Utf16::HasUnpairedSurrogate(code_units.begin(), code_units.size()) {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
            } else {
                length = MeasureWtf8_u16(code_units);
            }
        }
    }
    FactoryBase_Factory::NewNumberFromUint_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, length)
        .op_deref()
        .base
}

pub unsafe fn Runtime_WasmStringMeasureWtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringMeasureWtf8(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringMeasureWtf8(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let length = MeasureWtf8(isolate, string);
    FactoryBase_Factory::NewNumberFromUint_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, length)
        .op_deref()
        .base
}

pub unsafe fn Runtime_WasmStringEncodeWtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringEncodeWtf8(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringEncodeWtf8(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let mut memory = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let utf8_variant_value = RuntimeArguments::positive_smi_value_at(&raw const args.base, 2);
    let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 3),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let offset_double = RuntimeArguments::number_value_at(&raw const args.base, 4);
    let offset: usize = rt::f64_to_usize(offset_double);
    let utf8_variant = utf8_variant_value as Utf8Variant;
    let get_writable_bytes = __RT_impl_Runtime_WasmStringEncodeWtf8_Lambda {
        trusted_instance_data: &raw mut trusted_instance_data,
        memory: &raw mut memory,
    };
    local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_d4cad(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        offset,
        message_template::kWasmTrapMemOutOfBounds,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_WasmStringEncodeWtf8_Lambda {
    pub trusted_instance_data: *mut DirectHandle_WasmTrustedInstanceData,
    pub memory: *mut u32,
}

impl __RT_impl_Runtime_WasmStringEncodeWtf8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DisallowGarbageCollection) -> Vector_i8 {
        Vector_i8::new_i8_ptr(
            WasmTrustedInstanceData::memory_base(
                (*(*this).trusted_instance_data).op_arrow().op_arrow().op_arrow(),
                *(*this).memory,
            ) as *mut i8,
            WasmTrustedInstanceData::memory_size(
                (*(*this).trusted_instance_data).op_arrow().op_arrow().op_arrow(),
                *(*this).memory,
            ),
        )
    }
}

pub unsafe fn WasmStringEncodeWtf8ArrayImpl(
    isolate: *mut Isolate,
    utf8_variant_value: u32,
    string: DirectHandle_String_,
    mut array: DirectHandle_WasmArray,
    start: u32,
) -> Tagged_Object {
    let utf8_variant = utf8_variant_value as Utf8Variant;
    let get_writable_bytes = WasmStringEncodeWtf8ArrayImpl_Lambda { array: &raw mut array };
    local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_c608c(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        start as usize,
        message_template::kWasmTrapArrayOutOfBounds,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf8ArrayImpl_Lambda {
    pub array: *mut DirectHandle_WasmArray,
}

impl WasmStringEncodeWtf8ArrayImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DisallowGarbageCollection) -> Vector_i8 {
        Vector_i8::new_i8_ptr(
            WasmArray::ElementAddress((*(*this).array).op_arrow().op_arrow().op_arrow(), 0) as *mut i8,
            WasmArray::length((*(*this).array).op_arrow().op_arrow().op_arrow()) as usize,
        )
    }
}

pub unsafe fn Runtime_WasmStringEncodeWtf8Array(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringEncodeWtf8Array(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringEncodeWtf8Array(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let utf8_variant_value = RuntimeArguments::positive_smi_value_at(&raw const args.base, 0);
    let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let array = DirectHandle_WasmArray::new(
        Cast_WasmArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 2),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 3));
    WasmStringEncodeWtf8ArrayImpl(isolate, utf8_variant_value, string, array, start)
}

pub unsafe fn Runtime_WasmStringToUtf8Array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringToUtf8Array(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringToUtf8Array(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let shared = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    let mut length = MeasureWtf8(isolate, string);
    let kElemSize: i32 = 1;
    if length > WasmArray::MaxLength(kElemSize as u32) as u32 {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapArrayTooLarge,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    rt::large!(initial_value, WasmValue);
    WasmValue::ctor(initial_value, 0);
    let rtts = Heap::wasm_canonical_rtts(Isolate::heap(isolate));
    // This function can only get called from Wasm code, so we can safely assume
    // that the canonical RTT is still around.
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        Cast_Map_HeapObject_Tagged(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                rtts.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                if shared != 0 {
                    TypeCanonicalizer::kPredefinedArrayI8SharedIndex.base.index
                } else {
                    TypeCanonicalizer::kPredefinedArrayI8Index.base.index
                },
            )
            .base
            .GetHeapObjectAssumeWeak(),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let allocation: AllocationType = if shared != 0 { allocation_type::kSharedOld } else { allocation_type::kYoung };
    let mut array = Factory::NewWasmArray(
        Isolate::factory(isolate),
        kWasmI8.to_ValueType(),
        length,
        *initial_value,
        map,
        allocation,
        SKIP_WRITE_BARRIER,
    );
    let get_writable_bytes =
        __RT_impl_Runtime_WasmStringToUtf8Array_Lambda { array: &raw mut array, length: &raw mut length };
    let write_result = local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_f5f04(
        isolate,
        utf8_variant::kLossyUtf8,
        string,
        get_writable_bytes,
        0,
        message_template::kNone,
    );
    Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_WasmStringToUtf8Array_Lambda {
    pub array: *mut DirectHandle_WasmArray,
    pub length: *mut u32,
}

impl __RT_impl_Runtime_WasmStringToUtf8Array_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DisallowGarbageCollection) -> Vector_i8 {
        Vector_i8::new_i8_ptr(
            WasmArray::ElementAddress((*(*this).array).op_arrow().op_arrow().op_arrow(), 0) as *mut i8,
            *(*this).length as usize,
        )
    }
}

pub unsafe fn Runtime_WasmStringEncodeWtf16(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringEncodeWtf16(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringEncodeWtf16(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let memory = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let string = Cast_String__Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 2),
        SourceLocation::CurrentIfDebug(),
    );
    let offset_double = RuntimeArguments::number_value_at(&raw const args.base, 3);
    let offset: usize = rt::f64_to_usize(offset_double);
    let start = RuntimeArguments::positive_smi_value_at(&raw const args.base, 4);
    let length = RuntimeArguments::positive_smi_value_at(&raw const args.base, 5);
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_instance_data.op_arrow(), memory);
    if !IsInBounds_usize(offset, (length as usize).wrapping_mul(size_of::<u16>()), mem_size) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapMemOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    if (offset & 1) != 0 {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapUnalignedAccess,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let dst = WasmTrustedInstanceData::memory_base(trusted_instance_data.op_arrow(), memory).add(offset) as *mut u16;
    String_::WriteToFlat_u16(string, dst, start, length);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base)
}

pub unsafe fn Runtime_WasmStringAsWtf8(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringAsWtf8(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringAsWtf8(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut wtf8_length = MeasureWtf8(isolate, string);
    let mut array = DirectHandle_ByteArray::new_ByteArray(FactoryBase_Factory::NewByteArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        wtf8_length,
        allocation_type::kYoung,
        kTaggedAligned,
    ));
    let utf8_variant: Utf8Variant = utf8_variant::kWtf8;
    let get_writable_bytes =
        __RT_impl_Runtime_WasmStringAsWtf8_Lambda { array: &raw mut array, wtf8_length: &raw mut wtf8_length };
    local_EncodeWtf8_Lambda_Isolate_ptr_Utf8Variant_DirectHandle_String__La_34e9c(
        isolate,
        utf8_variant,
        string,
        get_writable_bytes,
        0,
        message_template::kWasmTrapArrayOutOfBounds,
    );
    Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_WasmStringAsWtf8_Lambda {
    pub array: *mut DirectHandle_ByteArray,
    pub wtf8_length: *mut u32,
}

impl __RT_impl_Runtime_WasmStringAsWtf8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DisallowGarbageCollection) -> Vector_i8 {
        Vector_i8::new_i8_ptr(
            PrimitiveArrayBase_ByteArray_u8::begin(
                (*(*this).array).op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
            ) as *mut i8,
            *(*this).wtf8_length as usize,
        )
    }
}

pub unsafe fn Runtime_WasmStringViewWtf8Encode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringViewWtf8Encode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringViewWtf8Encode(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data =
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug());
    let utf8_variant_value = RuntimeArguments::positive_smi_value_at(&raw const args.base, 1);
    let array = DirectHandle_ByteArray::new_Tagged_ByteArray(
        Cast_ByteArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 2),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let addr_double = RuntimeArguments::number_value_at(&raw const args.base, 3);
    let addr: usize = rt::f64_to_usize(addr_double);
    let start = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 4));
    let end = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 5));
    let memory = RuntimeArguments::positive_smi_value_at(&raw const args.base, 6);
    let utf8_variant = utf8_variant_value as Utf8Variant;
    let length = end.wrapping_sub(start) as usize;
    if !IsInBounds_usize(addr, length, WasmTrustedInstanceData::memory_size(trusted_instance_data.op_arrow(), memory)) {
        return ThrowWasmError(
            isolate,
            message_template::kWasmTrapMemOutOfBounds,
            initializer_list_DirectHandle_Object::new(),
        );
    }
    let memory_start = WasmTrustedInstanceData::memory_base(trusted_instance_data.op_arrow(), memory);
    let src = PrimitiveArrayBase_ByteArray_u8::begin(
        array.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
    )
    .offset(start as isize) as *const u8;
    let dst: *mut u8 = memory_start.add(addr);
    let mut surrogates = vector_usize::__Cr_new_ed013();
    let _surrogates = rt::guard(&raw mut surrogates);
    if utf8_variant != utf8_variant::kWtf8 {
        Wtf8::ScanForSurrogates(Vector_const_u8::new_u8_ptr(src, length), &raw mut surrogates);
        if utf8_variant == utf8_variant::kUtf8 && !vector_usize::__Cr_empty_const_71c0d(&raw const surrogates) {
            return ThrowWasmError(
                isolate,
                message_template::kWasmTrapStringIsolatedSurrogate,
                initializer_list_DirectHandle_Object::new(),
            );
        }
    }
    MemCopy(dst as *mut rt::c_void, src as *const rt::c_void, length);
    for surrogate in rt::values(
        vector_usize::__Cr_begin_0d1a4(&raw mut surrogates).__i_,
        vector_usize::__Cr_end_cc3a1(&raw mut surrogates).__i_,
    ) {
        Utf8::Encode(dst.add(surrogate) as *mut i8, Utf8::kBadChar, 0, false);
    }
    // Unused.
    Tagged_Object::new_TaggedImpl_1_usize(Tagged_Smi::new_usize(0).base)
}

pub unsafe fn Runtime_WasmStringViewWtf8Slice(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringViewWtf8Slice(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringViewWtf8Slice(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle_ByteArray::new_Tagged_ByteArray(
        Cast_ByteArray_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 1));
    let end = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 2));
    // This can't throw because the result can't be too long if the input wasn't,
    // and encoding failures are ruled out too because {start}/{end} are aligned.
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewStringFromUtf8_DirectHandle_ByteArray(
            Isolate::factory(isolate),
            array,
            start,
            end,
            utf8_variant::kWtf8,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_WasmStringFromCodePoint(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringFromCodePoint(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringFromCodePoint(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let code_point = NumberToUint32(RuntimeArguments::op_index(&raw const args.base, 0));
    let shared = RuntimeArguments::smi_value_at(&raw const args.base, 1);
    // `LookupSingleCharacterStringFromCode` might return an internalized string
    // if `code_point` is not one-byte, which is not shared.
    if (shared == 0 && code_point <= Utf16::kMaxNonSurrogateCharCode)
        || (shared != 0 && code_point <= String_::kMaxOneByteCharCode as u32)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                code_point as u16,
            )
            .op_deref()
            .base
            .base,
        );
    }
    if code_point > 0x10FFFF {
        // Allocate a new number to preserve the to-uint conversion (e.g. if
        // args[0] == -1, we want the error message to report 4294967295).
        return ThrowWasmError(
            isolate,
            message_template::kInvalidCodePoint,
            initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    code_point,
                ))] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            },
        );
    }
    if shared != 0 && code_point <= Utf16::kMaxNonSurrogateCharCode {
        let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
            FactoryBase_Factory::NewRawSharedTwoByteString(Isolate::factory(isolate) as *mut FactoryBase_Factory, 1)
                .ToHandleChecked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        CopyChars_u32_u16(
            SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
            &raw const code_point,
            1,
        );
        return Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base);
    }
    let mut char_buffer: [u16; 2] = [Utf16::LeadSurrogate(code_point), Utf16::TrailSurrogate(code_point)];
    let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
        (if shared != 0 {
            FactoryBase_Factory::NewRawSharedTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                size_of::<[i8; 2]>() as u32,
            )
        } else {
            FactoryBase_Factory::NewRawTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                size_of::<[i8; 2]>() as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
        })
        .ToHandleChecked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    CopyChars_u16_u16(
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
        &raw mut char_buffer as *const u16,
        size_of::<[i8; 2]>(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_WasmStringHash(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringHash(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringHash(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let string = Cast_String__Object_Tagged(
        RuntimeArguments::op_index(&raw const args.base, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let hash = Name::EnsureHash(string.op_arrow() as *mut Name);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(hash as i32).base)
}

pub unsafe fn Runtime_WasmStringAdd_NoMapCheck_Shared(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmStringAdd_NoMapCheck_Shared(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStringAdd_NoMapCheck_Shared(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 0),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let right = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut result = DirectHandle_String_::new();
    if Factory::WasmStringAddShared(Isolate::factory(isolate), left, right).ToHandle_String_(&raw mut result) {
        Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
    }
}

pub unsafe fn Runtime_WasmAllocateContinuation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmAllocateContinuation(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmAllocateContinuation(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        TrustedCast_94da(RuntimeArguments::op_index(&raw const args.base, 0), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let func_ref = DirectHandle_WasmFuncRef::new(
        Cast_WasmFuncRef_Object_Tagged(
            RuntimeArguments::op_index(&raw const args.base, 1),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let sig_id = CanonicalTypeIndex {
        base: TypeIndex { index: RuntimeArguments::smi_value_at(&raw const args.base, 2) as u32 },
    };
    let mut stack = StackPool::GetOrAllocate(Isolate::stack_pool(isolate));
    let _stack = rt::guard(&raw mut stack);
    let stack_obj = Factory::NewWasmStackObject(Isolate::factory(isolate), stack.get());
    let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_id);
    let mut parts = GetBufferSizeAndAlignmentFor_CanonicalValueType(Signature_CanonicalValueType::parameters(
        sig as *const Signature_CanonicalValueType,
    ));
    let arg_buffer_size: *mut i32 = get_0_i32_i32(&raw mut parts);
    let alignment: *mut i32 = get_1_i32_i32(&raw mut parts);
    (*StackMemory::jmpbuf(stack.op_arrow())).fp = kNullAddress;
    let arg_buffer = RoundDown_usize(
        StackMemory::base(stack.op_arrow()).wrapping_sub(*arg_buffer_size as usize),
        *alignment as isize,
    );
    StackMemory::set_arg_buffer(stack.op_arrow(), arg_buffer);
    (*StackMemory::jmpbuf(stack.op_arrow())).sp = arg_buffer;
    // Return address slot. The wrapper returns by switching to the parent
    // jump buffer and does not actually use this slot, but it is read by the
    // profiler.
    let p_1 = &raw mut (*StackMemory::jmpbuf(stack.op_arrow())).sp;
    *p_1 = (*p_1).wrapping_sub(kSystemPointerSize as usize);
    *Memory_usize((*StackMemory::jmpbuf(stack.op_arrow())).sp) = kNullAddress;
    (*StackMemory::jmpbuf(stack.op_arrow())).state = JumpBuffer::Suspended;
    (*StackMemory::jmpbuf(stack.op_arrow())).stack_limit = StackMemory::jslimit(stack.op_arrow());
    (*StackMemory::jmpbuf(stack.op_arrow())).is_on_central_stack = false;
    (*StackMemory::jmpbuf(stack.op_arrow())).parent = std::ptr::null_mut::<StackMemory>();
    StackMemory::set_index(stack.op_arrow(), vector_unique_ptr_StackMemory::size(Isolate::wasm_stacks(isolate)));
    // TODO(thibaudm): Store the WasmCodePointer instead.
    let key = StackEntryWrapperCacheKey::new(sig);
    let mut wrapper = WasmWrapperCache_StackEntryWrapperCacheKey::GetCompiled(
        GetWasmStackEntryWrapperCache() as *mut WasmWrapperCache_StackEntryWrapperCacheKey,
        isolate,
        key,
    );
    let _wrapper = rt::guard(&raw mut wrapper);
    (*StackMemory::jmpbuf(stack.op_arrow())).pc =
        WasmCode::instruction_start(WasmWrapperHandle::code(wrapper.op_arrow()));
    NativeModule::RegisterStackEntryWrapper(
        WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow().op_arrow().op_arrow()),
        shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper),
    );
    StackMemory::set_param_types(
        stack.op_arrow(),
        Signature_CanonicalValueType::parameters(sig as *const Signature_CanonicalValueType),
    );
    StackMemory::set_signature_id(stack.op_arrow(), CanonicalSig::index(sig));
    let cont = Factory::NewWasmContinuationObject(Isolate::factory(isolate), stack_obj);
    // Set the references after the heap allocation, so that they are not
    // immediately stale from a potential GC.
    StackMemory::set_func_ref(stack.op_arrow(), func_ref.op_deref());
    StackMemory::set_current_continuation(stack.op_arrow(), cont.op_deref());
    StackMemory::set_stack_obj(stack.op_arrow(), stack_obj.op_deref());
    vector_unique_ptr_StackMemory::emplace_back_unique_ptr_StackMemory(Isolate::wasm_stacks(isolate), &raw mut stack);
    Tagged_Object::new_TaggedImpl_1_usize(cont.op_deref().base.base)
}

pub unsafe fn Runtime_WasmTypeAssertionFailed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArgumentsWithoutHandles::new(args_length, args_object);
    __RT_impl_Runtime_WasmTypeAssertionFailed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTypeAssertionFailed(
    args: RuntimeArgumentsWithoutHandles,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"[FuzzerSecurityIssueHigh] Wasm type assertion violation")
}
