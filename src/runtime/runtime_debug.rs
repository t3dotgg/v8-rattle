// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-debug.cc

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_maybe::Just_ShouldThrow_148;
use crate::include::v8_promise::Promise;
use crate::include::v8_snapshot::snapshot_creator_function_code_handling;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string_view::string_view;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69;
use crate::src::builtins::builtins_iterator::IterableForEach_1_Lambda_Lambda_Lambda;
use crate::src::common::globals::{
    AllocationHint, ExternalArrayType, allocation_type, garbage_collection_reason, kExternalInt16Array,
    kExternalInt32Array, kExternalInt8Array, kExternalUint8Array, kStartAtReceiver, kThrowOnError, new_js_object_type,
    store_origin,
};
use crate::src::copies::base::flags::{Flags_SerializerFlag_u32, GCFlags};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Coverage;
use crate::src::copies::lib::__vector::vector::{
    vector_CoverageBlock, vector_CoverageFunction, vector_CoverageScript, vector_WasmFunction,
};
use crate::src::copies::lib::initializer_list::initializer_list_429d;
use crate::src::copies::lib::tuple::{
    get_0_const_i8_ptr_2df6, get_1_const_i8_ptr_e7c7, get_2_const_i8_ptr_108f, tuple_const_i8_ptr_a2e1,
};
use crate::src::debug::debug::{Debug, DebugScope, ReturnValueScope, StepInto, kIgnoreIfTopFrameBlackboxed};
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock, CoverageFunction, CoverageScript};
use crate::src::debug::debug_interface::BreakRightNow;
use crate::src::debug::debug_scopes::ScopeIterator;
use crate::src::debug::debug_wasm_objects::{
    AddWasmInstanceObjectInternalProperties, AddWasmModuleObjectInternalProperties,
    AddWasmTableObjectInternalProperties,
};
use crate::src::debug::interface_types::coverage_mode;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{InterpretedFrame, JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::{DisableEmbeddedBlobRefcounting, FreeCurrentEmbeddedBlob, Isolate};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::handles::handles::{
    DirectHandle_ArrayList, DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_JSAny,
    DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSGeneratorObject, DirectHandle_JSMapIterator,
    DirectHandle_JSObject, DirectHandle_JSPromise, DirectHandle_JSReceiver, DirectHandle_JSSetIterator,
    DirectHandle_Name, DirectHandle_Object, DirectHandle_Script, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    DirectHandle_Symbol, DirectHandle_WeakFixedArray, HandleScope, Handle_JSReceiver, Handle_String_,
    direct_handle_0fdf, direct_handle_4e2c, direct_handle_JSAny, direct_handle_JSCallable, direct_handle_JSFunction,
    direct_handle_JSPrototype, direct_handle_Object, direct_handle_Script_Tagged_Script_Isolate_ptr_140,
    direct_handle_Smi, direct_handle_Union_String__Undefined, handle_FixedArray, handle_String_,
};
use crate::src::handles::maybe_handles::MaybeHandle_JSArray;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::numbers::conversions::{NumberToInt32, NumberToUint32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_1ad4, Cast_2f53, Cast_4cfd, Cast_Boolean_Object_Tagged, Cast_FixedArray_Object_DirectHandle,
    Cast_FixedArray_d312, Cast_JSArrayBuffer_06f5, Cast_JSBoundFunction_094a, Cast_JSFunction_Object_Tagged,
    Cast_JSMapIterator_2f8b, Cast_JSObject_Object_DirectHandle, Cast_JSPromise_422a,
    Cast_JSPromise_Object_DirectHandle, Cast_JSProxy_Object_DirectHandle, Cast_JSSetIterator_1373,
    Cast_JSWeakRef_Object_DirectHandle, Cast_Script_Object_Tagged, Cast_String__c240, Cast_WasmModuleObject_fd85,
    Cast_WasmTableObject_f679, Cast_f1cd,
};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsJSArrayBuffer, IsJSBoundFunction, IsJSDeferredModuleNamespace, IsJSFunction, IsJSGeneratorObject,
    IsJSGlobalProxy, IsJSMapIterator, IsJSObject, IsJSPrimitiveWrapper, IsJSPromise, IsJSPromise_Tagged_HeapObject,
    IsJSProxy, IsJSSetIterator, IsJSWeakRef, IsWasmInstanceObject, IsWasmModuleObject, IsWasmTableObject,
};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_collection_iterator::{
    JSCollectionIterator, OrderedHashTableIterator_JSMapIterator_OrderedHashMap,
    OrderedHashTableIterator_JSSetIterator_OrderedHashSet,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_weak_refs::JSWeakRef;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsNull, IsNullOrUndefined, IsUndefined};
use crate::src::objects::property_details::NONE;
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::script::{
    Script, Script_Iterator_, Script_OffsetFlag, Script_PositionInfo, script_offset_flag, script_type,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{MakeWeak_JSGeneratorObject, Tagged_MaybeObject, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::runtime::runtime_utils::{MakePair, ObjectPair};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::snapshot::CreateSnapshotDataBlobInternal;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::wasm_code_manager::NativeModule;

pub unsafe fn Runtime_IterableForEach(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IterableForEach(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IterableForEach(args: RuntimeArguments, mut isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let iterable = RuntimeArguments::at_Object(&raw const args, 0);
    let mut callback = RuntimeArguments::at_JSReceiver(&raw const args, 1);
    let int_visitor =
        __RT_impl_Runtime_IterableForEach_Lambda_43 { isolate: &raw mut isolate, callback: &raw mut callback };
    let double_visitor =
        __RT_impl_Runtime_IterableForEach_Lambda_52 { isolate: &raw mut isolate, callback: &raw mut callback };
    let generic_visitor =
        __RT_impl_Runtime_IterableForEach_Lambda_61 { isolate: &raw mut isolate, callback: &raw mut callback };
    if IterableForEach_1_Lambda_Lambda_Lambda(
        isolate,
        DirectHandle_Object::new_Object(iterable),
        int_visitor,
        double_visitor,
        generic_visitor,
        std::ptr::null_mut::<usize>(),
        optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
    )
    .is_null()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_IterableForEach_Lambda_43 {
    pub isolate: *mut *mut Isolate,
    pub callback: *mut Handle_JSReceiver,
}

impl __RT_impl_Runtime_IterableForEach_Lambda_43 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle_Object; 1] =
            [DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
                val,
            ))];
        !Execution::Call(
            *(*this).isolate,
            DirectHandle_Object::new_JSReceiver(*(*this).callback),
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            )),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut argv)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .base
        .is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_IterableForEach_Lambda_52 {
    pub isolate: *mut *mut Isolate,
    pub callback: *mut Handle_JSReceiver,
}

impl __RT_impl_Runtime_IterableForEach_Lambda_52 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            val,
        ))];
        !Execution::Call(
            *(*this).isolate,
            DirectHandle_Object::new_JSReceiver(*(*this).callback),
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            )),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut argv)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .base
        .is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_IterableForEach_Lambda_61 {
    pub isolate: *mut *mut Isolate,
    pub callback: *mut Handle_JSReceiver,
}

impl __RT_impl_Runtime_IterableForEach_Lambda_61 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: DirectHandle_Object) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle_Object; 1] = [val];
        !Execution::Call(
            *(*this).isolate,
            DirectHandle_Object::new_JSReceiver(*(*this).callback),
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            )),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut argv)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .base
        .is_null()
    }
}

pub unsafe fn Runtime_DebugBreakOnBytecode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> ObjectPair {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugBreakOnBytecode(args, isolate)
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugBreakOnBytecode(args: RuntimeArguments, isolate: *mut Isolate) -> ObjectPair {
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Return value can be changed by debugger. Last set value will be used as
    // return value.
    let mut result_scope = rt::room!(ReturnValueScope);
    ReturnValueScope::ctor(&raw mut result_scope, Isolate::debug(isolate));
    let _result_scope = rt::guard(&raw mut result_scope);
    Debug::set_return_value(Isolate::debug(isolate), value.op_deref());
    // Get the top-most JavaScript frame.
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    if Isolate::debug_execution_mode(isolate) == DebugInfo::kBreakpoints {
        Debug::Break(
            Isolate::debug(isolate),
            JavaScriptStackFrameIterator::frame(&raw const it),
            direct_handle_JSFunction(
                {
                    let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
                    JavaScriptFrame::function(this_1)
                },
                isolate,
            ),
        );
    }
    // If the user requested to restart a frame, there is no need
    // to get the return value or check the bytecode for side-effects.
    if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
        let exception = Isolate::TerminateExecution(isolate);
        return MakePair(
            exception,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(bytecode::kIllegal as i32).base),
        );
    }
    let interpreted_frame = JavaScriptStackFrameIterator::frame(&raw const it) as *mut InterpretedFrame;
    if Isolate::debug_execution_mode(isolate) == DebugInfo::kSideEffects {
        let side_effect_check_failed: bool =
            !Debug::PerformSideEffectCheckAtBytecode(Isolate::debug(isolate), interpreted_frame);
        if side_effect_check_failed {
            return MakePair(
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(bytecode::kIllegal as i32).base),
            );
        }
    }
    let interrupt_object =
        StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
    if IsExceptionHole(interrupt_object) {
        return MakePair(
            interrupt_object,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(bytecode::kIllegal as i32).base),
        );
    }
    // Make sure to only access these objects after the side effect check and
    // interrupt handling, as both can allocate or modify debugger state.
    let bytecode_array = InterpretedFrame::GetOriginalBytecodeArray(interpreted_frame);
    let bytecode_offset: i32 = InterpretedFrame::GetBytecodeOffset(interpreted_frame);
    let bytecode = Bytecodes::FromByte(BytecodeArray::get(bytecode_array.op_arrow(), bytecode_offset));
    if Bytecodes::Returns(bytecode) {
        // If we are returning (or suspending), reset the bytecode array on the
        // interpreted stack frame to the non-debug variant so that the interpreter
        // entry trampoline sees the return/suspend bytecode rather than the
        // DebugBreak.
        InterpretedFrame::PatchBytecodeArray(interpreted_frame, bytecode_array);
    }
    MakePair(
        Debug::return_value(Isolate::debug(isolate)),
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(bytecode as i32).base),
    )
}

pub unsafe fn Runtime_DebugBreakAtEntry(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugBreakAtEntry(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugBreakAtEntry(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    // Get the top-most JavaScript frame. This is the debug target function.
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    // Check whether the next JS frame is closer than the last API entry.
    // if yes, then the call to the debug target came from JavaScript. Otherwise,
    // the call to the debug target came from API. Do not break for the latter.
    JavaScriptStackFrameIterator::Advance(&raw mut it);
    if !JavaScriptStackFrameIterator::done(&raw const it)
        && StackFrame::fp(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame)
            < (*Isolate::thread_local_top(isolate)).last_api_entry_
    {
        Debug::Break(Isolate::debug(isolate), JavaScriptStackFrameIterator::frame(&raw const it), function);
        if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
            return Isolate::TerminateExecution(isolate);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        SharedFunctionInfo::GetCode(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(), isolate)
            .base
            .base,
    )
}

pub unsafe fn Runtime_HandleDebuggerStatement(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HandleDebuggerStatement(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HandleDebuggerStatement(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if Debug::break_points_active(Isolate::debug(isolate)) {
        Debug::HandleDebugBreak(Isolate::debug(isolate), kIgnoreIfTopFrameBlackboxed, BreakReasons { bits_: 32 });
        if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
            return Isolate::TerminateExecution(isolate);
        }
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect)
}

pub unsafe fn Runtime_ScheduleBreak(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ScheduleBreak(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ScheduleBreak(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::RequestInterrupt(
        isolate,
        __RT_impl_Runtime_ScheduleBreak_Lambda::to_fn(&__RT_impl_Runtime_ScheduleBreak_Lambda { _empty: 0 }),
        std::ptr::null_mut::<rt::c_void>(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_ScheduleBreak_Lambda {
    pub _empty: u8,
}

impl __RT_impl_Runtime_ScheduleBreak_Lambda {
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
        BreakRightNow(isolate, BreakReasons { bits_: 128 });
    }
}

pub unsafe fn AddIteratorInternalProperties_JSMapIterator(
    isolate: *mut Isolate,
    mut result: DirectHandle_ArrayList,
    iterator: DirectHandle_JSMapIterator,
) -> DirectHandle_ArrayList {
    let mut kind: *const i8 = std::ptr::null::<i8>();
    match Map::instance_type(HeapObject::map(&raw const (*iterator.op_arrow().op_arrow().op_arrow()).base.base.base.base.base).op_arrow()) as i32 {
        2102 /* JS_MAP_KEY_ITERATOR_TYPE */ => {
            kind = c"keys".as_ptr();
        }
        2103 /* JS_MAP_KEY_VALUE_ITERATOR_TYPE */ | 2105 /* JS_SET_KEY_VALUE_ITERATOR_TYPE */ => {
            kind = c"entries".as_ptr();
        }
        2104 /* JS_MAP_VALUE_ITERATOR_TYPE */ | 2106 /* JS_SET_VALUE_ITERATOR_TYPE */ => {
            kind = c"values".as_ptr();
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[IteratorHasMore]]".as_ptr(),
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            OrderedHashTableIterator_JSMapIterator_OrderedHashMap::HasMore(
                iterator.op_arrow().op_arrow().op_arrow() as *mut OrderedHashTableIterator_JSMapIterator_OrderedHashMap
            ),
        )),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[IteratorIndex]]".as_ptr(),
            allocation_type::kYoung,
        )),
        direct_handle_Object(
            JSCollectionIterator::index(&raw const (*iterator.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        ),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[IteratorKind]]".as_ptr(),
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kind,
            allocation_type::kYoung,
        )),
        allocation_type::kYoung,
    );
    result
}

pub unsafe fn AddIteratorInternalProperties_JSSetIterator(
    isolate: *mut Isolate,
    mut result: DirectHandle_ArrayList,
    iterator: DirectHandle_JSSetIterator,
) -> DirectHandle_ArrayList {
    let mut kind: *const i8 = std::ptr::null::<i8>();
    match Map::instance_type(HeapObject::map(&raw const (*iterator.op_arrow().op_arrow().op_arrow()).base.base.base.base.base).op_arrow()) as i32 {
        2102 /* JS_MAP_KEY_ITERATOR_TYPE */ => {
            kind = c"keys".as_ptr();
        }
        2103 /* JS_MAP_KEY_VALUE_ITERATOR_TYPE */ | 2105 /* JS_SET_KEY_VALUE_ITERATOR_TYPE */ => {
            kind = c"entries".as_ptr();
        }
        2104 /* JS_MAP_VALUE_ITERATOR_TYPE */ | 2106 /* JS_SET_VALUE_ITERATOR_TYPE */ => {
            kind = c"values".as_ptr();
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[IteratorHasMore]]".as_ptr(),
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            OrderedHashTableIterator_JSSetIterator_OrderedHashSet::HasMore(
                iterator.op_arrow().op_arrow().op_arrow() as *mut OrderedHashTableIterator_JSSetIterator_OrderedHashSet
            ),
        )),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[IteratorIndex]]".as_ptr(),
            allocation_type::kYoung,
        )),
        direct_handle_Object(
            JSCollectionIterator::index(&raw const (*iterator.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        ),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"[[IteratorKind]]".as_ptr(),
            allocation_type::kYoung,
        )),
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kind,
            allocation_type::kYoung,
        )),
        allocation_type::kYoung,
    );
    result
}

impl Runtime {
    pub unsafe fn GetInternalProperties(isolate: *mut Isolate, object: DirectHandle_Object) -> MaybeHandle_JSArray {
        let mut result = ArrayList::New_Isolate(isolate, (8i32 * 2) as u32, allocation_type::kYoung);
        if IsJSObject(object.op_deref()) {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )),
                kStartAtReceiver,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::HasAccess(&raw const iter) {
                PrototypeIterator::Advance(&raw mut iter);
                let mut prototype = DirectHandle_Object::new_JSPrototype(
                    PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(&raw const iter),
                );
                if !PrototypeIterator::IsAtEnd(&raw const iter)
                    && PrototypeIterator::HasAccess(&raw const iter)
                    && IsJSGlobalProxy(object.op_deref())
                {
                    PrototypeIterator::Advance(&raw mut iter);
                    prototype = DirectHandle_Object::new_JSPrototype(
                        PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(&raw const iter),
                    );
                }
                if !IsNull(prototype.op_deref()) {
                    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                        isolate,
                        result,
                        DirectHandle_Object::new_String_(Factory::NewStringFromStaticChars_14(
                            Isolate::factory(isolate),
                            c"[[Prototype]]".as_ptr() as *const [i8; 14],
                            allocation_type::kYoung,
                        )),
                        prototype,
                        allocation_type::kYoung,
                    );
                }
            }
        }
        if IsJSBoundFunction(object.op_deref()) {
            let function = Cast_JSBoundFunction_094a(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[TargetFunction]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSCallable(direct_handle_JSCallable(
                    JSBoundFunction::bound_target_function(function.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[BoundThis]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_2d3d(direct_handle_0fdf(
                    JSBoundFunction::bound_this(function.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[BoundArgs]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSArray(Factory::NewJSArrayWithElements(
                    Isolate::factory(isolate),
                    DirectHandle_FixedArrayBase::new_FixedArray(Factory::CopyFixedArray(
                        Isolate::factory(isolate),
                        handle_FixedArray(
                            JSBoundFunction::bound_arguments(function.op_arrow().op_arrow().op_arrow()),
                            isolate,
                        ),
                    )),
                    TERMINAL_FAST_ELEMENTS_KIND,
                    allocation_type::kYoung,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSMapIterator(object.op_deref()) {
            let iterator = Cast_JSMapIterator_2f8b(object, SourceLocation::CurrentIfDebug());
            result = AddIteratorInternalProperties_JSMapIterator(isolate, result, iterator);
        } else if IsJSSetIterator(object.op_deref()) {
            let iterator = Cast_JSSetIterator_1373(object, SourceLocation::CurrentIfDebug());
            result = AddIteratorInternalProperties_JSSetIterator(isolate, result, iterator);
        } else if IsJSGeneratorObject(object.op_deref()) {
            let generator = Cast_4cfd(object, SourceLocation::CurrentIfDebug());
            let mut status: *const i8 = c"suspended".as_ptr();
            if JSGeneratorObject::is_closed(generator.op_arrow().op_arrow().op_arrow()) {
                status = c"closed".as_ptr();
            } else if JSGeneratorObject::is_executing(generator.op_arrow().op_arrow().op_arrow()) {
                status = c"running".as_ptr();
            }
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[GeneratorState]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    status,
                    allocation_type::kYoung,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[GeneratorFunction]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(direct_handle_JSFunction(
                    JSGeneratorObject::function(generator.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[GeneratorReceiver]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    JSGeneratorObject::receiver(generator.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSPromise(object.op_deref()) {
            let promise = Cast_JSPromise_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[PromiseState]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    JSPromise::Status(JSPromise::status(promise.op_arrow().op_arrow().op_arrow())),
                    allocation_type::kYoung,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[PromiseResult]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                if JSPromise::status(promise.op_arrow().op_arrow().op_arrow()) as i32 == Promise::kPending as i32 {
                    DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    ))
                } else {
                    direct_handle_Object(JSPromise::result(promise.op_arrow().op_arrow().op_arrow()), isolate)
                },
                allocation_type::kYoung,
            );
        } else if IsJSProxy(object.op_deref()) {
            let js_proxy = Cast_JSProxy_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[Handler]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSPrototype(direct_handle_JSPrototype(
                    JSProxy::handler(js_proxy.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[Target]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSPrototype(direct_handle_JSPrototype(
                    JSProxy::target(js_proxy.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[IsRevoked]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    JSProxy::IsRevoked(js_proxy.op_arrow().op_arrow().op_arrow()),
                )),
                allocation_type::kYoung,
            );
        } else if IsJSPrimitiveWrapper(object.op_deref()) {
            let js_value = Cast_f1cd(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[PrimitiveValue]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    JSPrimitiveWrapper::value(js_value.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSWeakRef(object.op_deref()) {
            let js_weak_ref = Cast_JSWeakRef_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[WeakRefTarget]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_a082(direct_handle_4e2c(
                    JSWeakRef::target(js_weak_ref.op_arrow().op_arrow().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSDeferredModuleNamespace(object.op_deref()) {
            let ns = Cast_2f53(object, SourceLocation::CurrentIfDebug());
            let mut status: *const i8 = std::ptr::null::<i8>();
            match Module::status(
                JSModuleNamespace::module(ns.op_arrow().op_arrow().op_arrow() as *const JSModuleNamespace).op_arrow(),
            ) {
                Module::kUnlinked => {
                    status = c"unlinked".as_ptr();
                }
                Module::kPreLinking | Module::kLinking => {
                    status = c"linking".as_ptr();
                }
                Module::kLinked => {
                    status = c"linked".as_ptr();
                }
                Module::kEvaluating => {
                    status = c"evaluating".as_ptr();
                }
                Module::kEvaluatingAsync => {
                    status = c"evaluating-async".as_ptr();
                }
                Module::kEvaluated => {
                    status = c"evaluated".as_ptr();
                }
                Module::kEvaluatedError => {
                    status = c"errored".as_ptr();
                }
                _ => {}
            }
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"[[ModuleStatus]]".as_ptr(),
                    allocation_type::kYoung,
                )),
                DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    status,
                    allocation_type::kYoung,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSArrayBuffer(object.op_deref()) {
            let js_array_buffer = Cast_JSArrayBuffer_06f5(object, SourceLocation::CurrentIfDebug());
            if JSArrayBuffer::was_detached(js_array_buffer.op_arrow().op_arrow().op_arrow()) {
                // Mark a detached JSArrayBuffer and such and don't even try to
                // create views for it, since the TypedArray constructors will
                // throw a TypeError when the underlying buffer is detached.
                result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                    isolate,
                    result,
                    DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"[[IsDetached]]".as_ptr(),
                        allocation_type::kYoung,
                    )),
                    DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                    allocation_type::kYoung,
                );
            } else {
                let byte_length = JSArrayBuffer::byte_length(js_array_buffer.op_arrow().op_arrow().op_arrow());
                {
                    let mut t_1 = rt::room!([tuple_const_i8_ptr_a2e1; 4]);
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1) = tuple_const_i8_ptr_a2e1::new_i8_array_ref_7e6d(
                        c"[[Int8Array]]".as_ptr() as *const [i8; 14],
                        kExternalInt8Array,
                        1,
                    );
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1).add(1) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_79d9(
                            c"[[Uint8Array]]".as_ptr() as *const [i8; 15],
                            kExternalUint8Array,
                            1,
                        );
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1).add(2) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_79d9(
                            c"[[Int16Array]]".as_ptr() as *const [i8; 15],
                            kExternalInt16Array,
                            2,
                        );
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1).add(3) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_79d9(
                            c"[[Int32Array]]".as_ptr() as *const [i8; 15],
                            kExternalInt32Array,
                            4,
                        );
                    let range_1 =
                        initializer_list_429d { __begin_: &raw mut t_1 as *const tuple_const_i8_ptr_a2e1, __size_: 4 };
                    for at_1 in rt::each(range_1.begin(), range_1.end()) {
                        let mut parts = *at_1;
                        let name: *mut *const i8 = get_0_const_i8_ptr_2df6(&raw mut parts);
                        let type_: *mut ExternalArrayType = get_1_const_i8_ptr_e7c7(&raw mut parts);
                        let elem_size: *mut usize = get_2_const_i8_ptr_108f(&raw mut parts);
                        if rt::rem(byte_length, *elem_size) != 0 {
                            continue;
                        }
                        let length: usize = rt::div(byte_length, *elem_size);
                        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                            isolate,
                            result,
                            DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                *name,
                                allocation_type::kYoung,
                            )),
                            DirectHandle_Object::new_JSTypedArray(Factory::NewJSTypedArray(
                                Isolate::factory(isolate),
                                *type_,
                                js_array_buffer,
                                0,
                                length,
                                false,
                            )),
                            allocation_type::kYoung,
                        );
                    }
                }
                result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                    isolate,
                    result,
                    DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"[[ArrayBufferByteLength]]".as_ptr(),
                        allocation_type::kYoung,
                    )),
                    DirectHandle_Object::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromSize_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        byte_length,
                    )),
                    allocation_type::kYoung,
                );
                let mut backing_store =
                    JSArrayBuffer::GetBackingStore(js_array_buffer.op_arrow().op_arrow().op_arrow());
                let _backing_store = rt::guard(&raw mut backing_store);
                let mut array_buffer_data = DirectHandle_Object::new();
                if backing_store.to_bool() {
                    array_buffer_data = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        BackingStore::id(backing_store.op_arrow()),
                    ));
                } else {
                    array_buffer_data = DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                }
                result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                    isolate,
                    result,
                    DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"[[ArrayBufferData]]".as_ptr(),
                        allocation_type::kYoung,
                    )),
                    array_buffer_data,
                    allocation_type::kYoung,
                );
                let memory_symbol =
                    DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::array_buffer_wasm_memory_symbol(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                let memory_object = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSReceiver::new_JSArrayBuffer(js_array_buffer),
                    DirectHandle_Name::new_Symbol_DirectHandle_Symbol(memory_symbol),
                    AllowAllocation::new(true),
                ));
                if !IsUndefined(memory_object.op_deref()) {
                    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                        isolate,
                        result,
                        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"[[WebAssemblyMemory]]".as_ptr(),
                            allocation_type::kYoung,
                        )),
                        memory_object,
                        allocation_type::kYoung,
                    );
                }
            }
        } else if IsWasmInstanceObject(object.op_deref()) {
            result = AddWasmInstanceObjectInternalProperties(
                isolate,
                result,
                Cast_1ad4(object, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWasmModuleObject(object.op_deref()) {
            result = AddWasmModuleObjectInternalProperties(
                isolate,
                result,
                Cast_WasmModuleObject_fd85(object, SourceLocation::CurrentIfDebug()),
            );
        } else if IsWasmTableObject(object.op_deref()) {
            result = AddWasmTableObjectInternalProperties(
                isolate,
                result,
                Cast_WasmTableObject_f679(object, SourceLocation::CurrentIfDebug()),
            );
        }
        MaybeHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(ArrayList::ToFixedArray(
                isolate,
                result,
                allocation_type::kYoung,
            )),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        ))
    }
}

pub unsafe fn Runtime_GetGeneratorScopeCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetGeneratorScopeCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetGeneratorScopeCount(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSGeneratorObject(RuntimeArguments::op_index(&raw const args, 0)) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // Check arguments.
    let gen_ = RuntimeArguments::at_JSGeneratorObject(&raw const args, 0);
    // Only inspect suspended generator scopes.
    if !JSGeneratorObject::is_suspended(gen_.op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // Count the visible scopes.
    let mut n: i32 = 0;
    {
        let mut it = rt::room!(ScopeIterator);
        ScopeIterator::ctor_Handle_JSGeneratorObject(&raw mut it, isolate, gen_);
        let _it = rt::guard(&raw mut it);
        while !ScopeIterator::Done(&raw const it) {
            n = n.wrapping_add(1);
            ScopeIterator::Next(&raw mut it);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(n).base)
}

pub unsafe fn Runtime_GetGeneratorScopeDetails(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetGeneratorScopeDetails(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetGeneratorScopeDetails(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSGeneratorObject(RuntimeArguments::op_index(&raw const args, 0)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Check arguments.
    let gen_ = RuntimeArguments::at_JSGeneratorObject(&raw const args, 0);
    let index = NumberToInt32(RuntimeArguments::op_index(&raw const args, 1));
    // Only inspect suspended generator scopes.
    if !JSGeneratorObject::is_suspended(gen_.op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Find the requested scope.
    let mut n: i32 = 0;
    let mut it = rt::room!(ScopeIterator);
    ScopeIterator::ctor_Handle_JSGeneratorObject(&raw mut it, isolate, gen_);
    let _it = rt::guard(&raw mut it);
    while !ScopeIterator::Done(&raw const it) && n < index {
        n = n.wrapping_add(1);
        ScopeIterator::Next(&raw mut it);
    }
    if ScopeIterator::Done(&raw const it) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ScopeIterator::MaterializeScopeDetails(&raw mut it).op_deref().base.base)
}

pub unsafe fn SetScopeVariableValue(
    it: *mut ScopeIterator,
    index: i32,
    variable_name: Handle_String_,
    new_value: DirectHandle_Object,
) -> bool {
    let mut n: i32 = 0;
    while !ScopeIterator::Done(it) && n < index {
        n = n.wrapping_add(1);
        ScopeIterator::Next(it);
    }
    if ScopeIterator::Done(it) {
        return false;
    }
    ScopeIterator::SetVariableValue(it, variable_name, new_value)
}

pub unsafe fn Runtime_SetGeneratorScopeVariableValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetGeneratorScopeVariableValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetGeneratorScopeVariableValue(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let gen_ = RuntimeArguments::at_JSGeneratorObject(&raw const args, 0);
    let index = NumberToInt32(RuntimeArguments::op_index(&raw const args, 1));
    let variable_name = RuntimeArguments::at_String_(&raw const args, 2);
    let new_value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 3));
    let mut it = rt::room!(ScopeIterator);
    ScopeIterator::ctor_Handle_JSGeneratorObject(&raw mut it, isolate, gen_);
    let _it = rt::guard(&raw mut it);
    let res = SetScopeVariableValue(&raw mut it, index, variable_name, new_value);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(res).base.base.base)
}

pub unsafe fn Runtime_GetBreakLocations(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetBreakLocations(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetBreakLocations(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!(Debug::is_active(Isolate::debug(isolate)), V8_Fatal, c"isolate->debug()->is_active()");
    let fun = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(fun.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    // Find the number of break points
    let break_locations = Debug::GetSourceBreakLocations(isolate, shared);
    if IsUndefined(break_locations.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Return array as JS array
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(Cast_FixedArray_Object_DirectHandle(
                break_locations,
                SourceLocation::CurrentIfDebug(),
            )),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_IsBreakOnException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsBreakOnException(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsBreakOnException(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let type_arg = NumberToUint32(RuntimeArguments::op_index(&raw const args, 0));
    let type_ = type_arg;
    let result = Debug::IsBreakOnException(Isolate::debug(isolate), type_);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result as i32).base)
}

pub unsafe fn Runtime_ClearStepping(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ClearStepping(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ClearStepping(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!(Debug::is_active(Isolate::debug(isolate)), V8_Fatal, c"isolate->debug()->is_active()");
    Debug::ClearStepping(Isolate::debug(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DebugGetLoadedScriptIds(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugGetLoadedScriptIds(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugGetLoadedScriptIds(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut instances = DirectHandle_FixedArray::new();
    {
        let mut debug_scope = rt::room!(DebugScope);
        DebugScope::ctor(&raw mut debug_scope, Isolate::debug(isolate));
        let _debug_scope = rt::guard(&raw mut debug_scope);
        // Fill the script objects.
        instances = Debug::GetLoadedScripts(Isolate::debug(isolate));
    }
    // Convert the script objects to proper JS objects.
    let instances_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*instances.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..instances_len {
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    instances.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            instances.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Smi::FromInt(Script::id(script.op_arrow().op_arrow().op_arrow())),
        );
    }
    // Return result as a JS array.
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(instances),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_FunctionGetInferredName(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetInferredName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetInferredName(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let f = RuntimeArguments::op_index(&raw const args, 0);
    if IsJSFunction(f) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::inferred_name(
                JSFunction::shared(Cast_JSFunction_Object_Tagged(f, SourceLocation::CurrentIfDebug()).op_arrow())
                    .op_arrow(),
            )
            .base
            .base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base)
}

pub unsafe fn Runtime_CollectGarbage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CollectGarbage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CollectGarbage(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Heap::PreciseCollectAllGarbage(
        Isolate::heap(isolate),
        GCFlags::new_GCFlag(gc_flag::kNoFlags),
        garbage_collection_reason::kRuntime,
        kNoGCCallbackFlags,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ScriptLinePosition(isolate: *mut Isolate, script: DirectHandle_Script, int_line: i32) -> i32 {
    if int_line < 0 {
        return -1;
    }
    let line = int_line as u32;
    if Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm {
        // Wasm positions are relative to the start of the module.
        return 0;
    }
    Script::InitLineEnds(isolate, script);
    let line_ends_array = Cast_FixedArray_d312(
        Script::line_ends(script.op_arrow().op_arrow().op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let line_count = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*line_ends_array.op_arrow()).base.base,
    ));
    if line == 0 {
        return 0;
    }
    // If line == line_count, we return the first position beyond the last line.
    if line > line_count {
        return -1;
    }
    Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
        line_ends_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
        line.wrapping_sub(1),
    ))
    .wrapping_add(1)
}

pub unsafe fn ScriptLinePositionWithOffset(
    isolate: *mut Isolate,
    script: DirectHandle_Script,
    line: i32,
    offset: i32,
) -> i32 {
    if line < 0 || offset < 0 {
        return -1;
    }
    if line == 0 || offset == 0 {
        return ScriptLinePosition(isolate, script, line).wrapping_add(offset);
    }
    let mut info = Script_PositionInfo::new();
    if !Script::GetPositionInfo_DirectHandle_Script(script, offset, &raw mut info, script_offset_flag::kNoOffset) {
        return -1;
    }
    let total_line: i32 = info.line.wrapping_add(line);
    ScriptLinePosition(isolate, script, total_line)
}

pub unsafe fn GetJSPositionInfo(
    script: DirectHandle_Script,
    position: i32,
    offset_flag: Script_OffsetFlag,
    isolate: *mut Isolate,
) -> DirectHandle_Object {
    let mut info = Script_PositionInfo::new();
    if !Script::GetPositionInfo_DirectHandle_Script(script, position, &raw mut info, offset_flag) {
        return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    let is_wasm_script: bool = Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm;
    let sourceText = DirectHandle_String_::new_String_(if is_wasm_script {
        Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    } else {
        Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            handle_String_(
                Cast_String__c240(
                    Script::source(script.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            info.line_start as u32,
            info.line_end as u32,
        )
    });
    let jsinfo = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::script_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_Script_DirectHandle_Script(script),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::position_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(position), isolate)),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::line_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(info.line), isolate)),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::column_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(info.column), isolate)),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::sourceText_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_String__DirectHandle_String_(sourceText),
        NONE,
    );
    DirectHandle_Object::new_JSObject_DirectHandle_JSObject(jsinfo)
}

pub unsafe fn ScriptLocationFromLine(
    isolate: *mut Isolate,
    script: DirectHandle_Script,
    opt_line: DirectHandle_Object,
    opt_column: DirectHandle_Object,
    offset: i32,
) -> DirectHandle_Object {
    let mut line: i32 = 0;
    if !IsNullOrUndefined(opt_line.op_deref()) {
        rt::check!(IsNumber(opt_line.op_deref()), V8_Fatal, c"IsNumber(*opt_line)");
        line = NumberToInt32(opt_line.op_deref())
            .wrapping_sub(Script::line_offset(script.op_arrow().op_arrow().op_arrow()));
    }
    let mut column: i32 = 0;
    if !IsNullOrUndefined(opt_column.op_deref()) {
        rt::check!(IsNumber(opt_column.op_deref()), V8_Fatal, c"IsNumber(*opt_column)");
        column = NumberToInt32(opt_column.op_deref());
        if line == 0 {
            column = column.wrapping_sub(Script::column_offset(script.op_arrow().op_arrow().op_arrow()));
        }
    }
    let line_position = ScriptLinePositionWithOffset(isolate, script, line, offset);
    if line_position < 0 || column < 0 {
        return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    GetJSPositionInfo(script, line_position.wrapping_add(column), script_offset_flag::kNoOffset, isolate)
}

// Slow traversal over all scripts on the heap.
pub unsafe fn GetScriptById(isolate: *mut Isolate, needle: i32, result: *mut DirectHandle_Script) -> bool {
    rt::large!(iterator, Script_Iterator_);
    Script_Iterator_::ctor(iterator, isolate);
    let mut script = Script_Iterator_::Next(iterator);
    while !script.base.is_null() {
        if Script::id(script.op_arrow()) == needle {
            *result = direct_handle_Script_Tagged_Script_Isolate_ptr_140(script, isolate);
            return true;
        }
        script = Script_Iterator_::Next(iterator);
    }
    false
}

pub unsafe fn Runtime_ScriptLocationFromLine2(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ScriptLocationFromLine2(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ScriptLocationFromLine2(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scriptid = NumberToInt32(RuntimeArguments::op_index(&raw const args, 0));
    let opt_line = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let opt_column = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let offset = NumberToInt32(RuntimeArguments::op_index(&raw const args, 3));
    let mut script = DirectHandle_Script::new();
    rt::check!(
        GetScriptById(isolate, scriptid, &raw mut script),
        V8_Fatal,
        c"GetScriptById(isolate, scriptid, &script)"
    );
    ScriptLocationFromLine(isolate, script, opt_line, opt_column, offset).op_deref()
}

pub unsafe fn Runtime_DebugOnFunctionCall(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugOnFunctionCall(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugOnFunctionCall(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let receiver = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        // Ensure that the callee will perform debug check on function call too.
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(fun.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Debug::DeoptimizeFunction(Isolate::debug(isolate), shared);
        if Isolate::debug_execution_mode(isolate) == DebugInfo::kSideEffects {
            if !Debug::PerformSideEffectCheck(Isolate::debug(isolate), fun, receiver) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
        } else if Debug::last_step_action(Isolate::debug(isolate)) >= StepInto
            || Debug::step_over_enters_functions(Isolate::debug(isolate))
            || Debug::break_on_next_function_call(Isolate::debug(isolate))
        {
            Debug::PrepareStepIn(Isolate::debug(isolate), fun);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DebugPrepareStepInSuspendedGenerator(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrepareStepInSuspendedGenerator(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrepareStepInSuspendedGenerator(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Debug::PrepareStepInSuspendedGenerator(Isolate::debug(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn MakeRangeObject(isolate: *mut Isolate, range: *const CoverageBlock) -> DirectHandle_JSObject {
    let factory = Isolate::factory(isolate);
    let start_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"start".as_ptr(), __size_: 5 },
    ));
    let end_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"end".as_ptr(), __size_: 3 },
    ));
    let count_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"count".as_ptr(), __size_: 5 },
    ));
    let range_obj = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        range_obj,
        DirectHandle_Name::new_String__DirectHandle_String_(start_string),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            (*range).start,
        )),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        range_obj,
        DirectHandle_Name::new_String__DirectHandle_String_(end_string),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            (*range).end,
        )),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        range_obj,
        DirectHandle_Name::new_String__DirectHandle_String_(count_string),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            (*range).count,
        )),
        NONE,
    );
    range_obj
}

pub unsafe fn Runtime_DebugCollectCoverage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugCollectCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugCollectCoverage(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Collect coverage data.
    let mut coverage = unique_ptr_Coverage::new_default_delete_Coverage_0();
    let _coverage = rt::guard(&raw mut coverage);
    if Isolate::is_best_effort_code_coverage(isolate) {
        unique_ptr_Coverage::op_assign(&raw mut coverage, &mut rt::scoped(Coverage::CollectBestEffort(isolate)).0);
    } else {
        unique_ptr_Coverage::op_assign(&raw mut coverage, &mut rt::scoped(Coverage::CollectPrecise(isolate)).0);
    }
    let factory = Isolate::factory(isolate);
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = vector_CoverageScript::size(coverage.op_arrow() as *const vector_CoverageScript) as i32;
    // Prepare property keys.
    let scripts_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        num_scripts as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let script_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::script_string(
        factory as *mut FactoryBase_Factory,
    ));
    for i in 0..num_scripts {
        let script_data: *const CoverageScript =
            vector_CoverageScript::at(coverage.op_arrow() as *mut vector_CoverageScript, i as usize);
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let mut ranges = vector_CoverageBlock::new();
        let _ranges = rt::guard(&raw mut ranges);
        let num_functions = vector_CoverageFunction::size(&raw const (*script_data).functions) as i32;
        for j in 0..num_functions {
            let function_data: *const CoverageFunction =
                vector_CoverageFunction::op_index(&raw const (*script_data).functions, j as usize);
            vector_CoverageBlock::__Cr_emplace_back_i32_ref_i32_ref_u32_ref_i32_ref_i32_ref_u32_ref_1084_3e730(
                &raw mut ranges,
                &raw const (*function_data).start,
                &raw const (*function_data).end,
                &raw const (*function_data).count,
            );
            let mut k: usize = 0;
            while k < vector_CoverageBlock::size(&raw const (*function_data).blocks) {
                let block_data: *const CoverageBlock =
                    vector_CoverageBlock::op_index_const(&raw const (*function_data).blocks, k);
                vector_CoverageBlock::__Cr_emplace_back_i32_ref_i32_ref_u32_ref_i32_ref_i32_ref_u32_ref_1084_3e730(
                    &raw mut ranges,
                    &raw const (*block_data).start,
                    &raw const (*block_data).end,
                    &raw const (*block_data).count,
                );
                k = k.wrapping_add(1);
            }
        }
        let num_ranges = vector_CoverageBlock::size(&raw const ranges) as i32;
        let ranges_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            num_ranges as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        for j in 0..num_ranges {
            let range_object = MakeRangeObject(isolate, vector_CoverageBlock::op_index(&raw mut ranges, j as usize));
            TaggedArrayBase_FixedArray_Object::set(
                ranges_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                j as u32,
                Tagged_Object::new_TaggedImpl_1_usize(range_object.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let script_obj = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(ranges_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(script_obj),
            DirectHandle_Name::new_String__DirectHandle_String_(script_string),
            DirectHandle_Object::new_Union_String__Undefined(direct_handle_Union_String__Undefined(
                Script::source((*script_data).script.op_arrow().op_arrow()),
                isolate,
            )),
            NONE,
        );
        TaggedArrayBase_FixedArray_Object::set(
            scripts_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i as u32,
            Tagged_Object::new_TaggedImpl_1_usize(script_obj.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(scripts_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_DebugCollectWasmCoverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugCollectWasmCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugCollectWasmCoverage(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Collect Wasm coverage data.
    let mut coverage = Coverage::CollectWasmData(isolate);
    let _coverage = rt::guard(&raw mut coverage);
    let factory = Isolate::factory(isolate);
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = vector_CoverageScript::size(coverage.op_arrow() as *const vector_CoverageScript) as i32;
    let scripts_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        num_scripts as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    for i in 0..num_scripts {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let script_data: *const CoverageScript =
            vector_CoverageScript::at(coverage.op_arrow() as *mut vector_CoverageScript, i as usize);
        let script = (*script_data).script;
        let mut native_module = Script::wasm_native_module(script.op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let mut ranges = vector_CoverageBlock::new();
        let _ranges = rt::guard(&raw mut ranges);
        let num_functions = vector_CoverageFunction::size(&raw const (*script_data).functions) as i32;
        let code_start = if num_functions > 0 {
            (*vector_WasmFunction::op_index_const(
                &raw const (*module).functions,
                (*module).num_imported_functions as usize,
            ))
            .code
            .offset()
        } else {
            0u32
        } as i32;
        for j in 0..num_functions {
            let function_index = (*module).num_imported_functions.wrapping_add(j as u32) as i32;
            let function_start_offset: u32 =
                (*vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize))
                    .code
                    .offset();
            let function_data: *const CoverageFunction =
                vector_CoverageFunction::op_index(&raw const (*script_data).functions, j as usize);
            let mut k: usize = 0;
            while k < vector_CoverageBlock::size(&raw const (*function_data).blocks) {
                let block_data: *const CoverageBlock =
                    vector_CoverageBlock::op_index_const(&raw const (*function_data).blocks, k);
                vector_CoverageBlock::emplace_back_u32_u32_u32_ref(
                    &raw mut ranges,
                    &mut function_start_offset.wrapping_sub(code_start as u32).wrapping_add((*block_data).start as u32),
                    &mut function_start_offset.wrapping_sub(code_start as u32).wrapping_add((*block_data).end as u32),
                    &raw const (*block_data).count,
                );
                k = k.wrapping_add(1);
            }
        }
        let num_ranges = vector_CoverageBlock::size(&raw const ranges) as i32;
        let ranges_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            num_ranges as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        for j in 0..num_ranges {
            let range_object = MakeRangeObject(isolate, vector_CoverageBlock::op_index(&raw mut ranges, j as usize));
            TaggedArrayBase_FixedArray_Object::set(
                ranges_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                j as u32,
                Tagged_Object::new_TaggedImpl_1_usize(range_object.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let ranges_obj = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(ranges_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            scripts_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i as u32,
            Tagged_Object::new_TaggedImpl_1_usize(ranges_obj.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(scripts_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_DebugTogglePreciseCoverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugTogglePreciseCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugTogglePreciseCoverage(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let enable = Boolean::ToBool(
        Cast_Boolean_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug())
            .op_arrow(),
        isolate,
    );
    Coverage::SelectMode(isolate, if enable { coverage_mode::kPreciseCount } else { coverage_mode::kBestEffort });
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DebugToggleBlockCoverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugToggleBlockCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugToggleBlockCoverage(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let enable = Boolean::ToBool(
        Cast_Boolean_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug())
            .op_arrow(),
        isolate,
    );
    Coverage::SelectMode(isolate, if enable { coverage_mode::kBlockCount } else { coverage_mode::kBestEffort });
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IncBlockCounter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IncBlockCounter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IncBlockCounter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_DebugAsyncFunctionSuspended(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugAsyncFunctionSuspended(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugAsyncFunctionSuspended(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 0));
    let outer_promise = DirectHandle_JSPromise::new_JSPromise(RuntimeArguments::at_JSPromise(&raw const args, 1));
    let reject_handler = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 2));
    let generator = DirectHandle_JSGeneratorObject::new_JSGeneratorObject(RuntimeArguments::at_JSGeneratorObject(
        &raw const args,
        3,
    ));
    // Allocate the throwaway promise and fire the appropriate init
    // hook for the throwaway promise (passing the {promise} as its
    // parent).
    let throwaway = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromiseWithoutHook(Isolate::factory(isolate)));
    let kSkipFrameCount: i32 = 1;
    Isolate::OnAsyncFunctionSuspended(isolate, throwaway, promise, kSkipFrameCount);
    // The Promise will be thrown away and not handled, but it
    // shouldn't trigger unhandled reject events as its work is done
    JSPromise::set_has_handler(throwaway.op_arrow().op_arrow().op_arrow(), true);
    // Enable proper debug support for promises.
    if Debug::is_active(Isolate::debug(isolate)) {
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSFunction_DirectHandle_JSFunction(reject_handler),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::promise_forwarding_handler_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
        // Mark the dependency to {outer_promise} in case the {throwaway}
        // Promise is found on the Promise stack
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSPromise(throwaway),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::promise_handled_by_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(outer_promise),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
        let awaited_by_holder =
            DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
            ));
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            awaited_by_holder.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            0,
            Tagged_MaybeObject::new_Weak_JSGeneratorObject(MakeWeak_JSGeneratorObject(generator.op_deref())),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSPromise(promise),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::promise_awaited_by_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_WeakFixedArray(awaited_by_holder),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Check();
    }
    Tagged_Object::new_TaggedImpl_1_usize(throwaway.op_deref().base.base)
}

pub unsafe fn Runtime_DebugPromiseThen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPromiseThen(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPromiseThen(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if IsJSPromise_Tagged_HeapObject(promise.op_deref().base) {
        Isolate::OnPromiseThen(isolate, Cast_JSPromise_422a(promise, SourceLocation::CurrentIfDebug()));
    }
    Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base)
}

pub unsafe fn Runtime_ProfileCreateSnapshotDataBlob(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ProfileCreateSnapshotDataBlob(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ProfileCreateSnapshotDataBlob(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisableEmbeddedBlobRefcounting();
    // We use this flag to tell the serializer not to finalize/seal RO space -
    // this already happened after deserializing the main Isolate.
    let blob = CreateSnapshotDataBlobInternal(
        snapshot_creator_function_code_handling::kClear,
        *__RT_impl_Runtime_ProfileCreateSnapshotDataBlob_kNoEmbeddedSource.p(),
        __RT_impl_Runtime_ProfileCreateSnapshotDataBlob_kSerializerFlags,
    );
    if !(blob.data as *mut i8).is_null() {
        rt::operator_delete(blob.data as *mut rt::c_void);
    }
    // Track the embedded blob size as well.
    let d = EmbeddedData::FromBlob_Isolate_ptr(isolate);
    PrintF(
        c"Embedded blob is %d bytes\n".as_ptr(),
        rt::va!(EmbeddedData::code_size(&raw const d).wrapping_add(EmbeddedData::data_size(&raw const d)) as i32),
    );
    FreeCurrentEmbeddedBlob();
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub static __RT_impl_Runtime_ProfileCreateSnapshotDataBlob_kNoEmbeddedSource: rt::Const<*mut i8> =
    rt::Const::new(std::ptr::null_mut::<i8>());

// We use this flag to tell the serializer not to finalize/seal RO space -
// this already happened after deserializing the main Isolate.
pub const __RT_impl_Runtime_ProfileCreateSnapshotDataBlob_kSerializerFlags: Flags_SerializerFlag_u32 =
    Flags_SerializerFlag_u32 { mask_: 2 };
