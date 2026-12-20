// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-debug.cc

use crate::instance_types;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_maybe::v8_Just_T_148_b0ff5;
use crate::include::v8_promise::Promise;
use crate::include::v8_snapshot::snapshot_creator_function_code_handling;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_Coverage;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_CoverageBlock, vector_CoverageFunction, vector_CoverageScript, vector_WasmFunction,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_const_i8_ptr_a2e1;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::builtins::builtins_iterator::IterableForEach_1_Lambda_Lambda_Lambda;
use crate::src::common::globals::{
    AllocationHint, ShouldThrow, allocation_type, garbage_collection_reason, kExternalInt16Array, kExternalInt32Array,
    kExternalInt8Array, kExternalUint8Array, kStartAtReceiver, kThrowOnError, new_js_object_type, store_origin,
};
use crate::src::copies::lib::tuple::{get_0_const_i8_ptr_2df6, get_1_const_i8_ptr_e7c7, get_2_const_i8_ptr_108f};
use crate::src::debug::debug::{Debug, DebugScope, ReturnValueScope, StepInto, kIgnoreIfTopFrameBlackboxed};
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock, CoverageScript};
use crate::src::debug::debug_interface::BreakRightNow;
use crate::src::debug::debug_scopes::ScopeIterator;
use crate::src::debug::debug_wasm_objects::{
    AddWasmInstanceObjectInternalProperties, AddWasmModuleObjectInternalProperties,
    AddWasmTableObjectInternalProperties,
};
use crate::src::debug::interface_types::coverage_mode;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{InterpretedFrame, JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::{DisableEmbeddedBlobRefcounting, FreeCurrentEmbeddedBlob, Isolate};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_Object, direct_handle_Smi,
    internal_direct_handle_T_Isolate_ptr_140_5390d, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_direct_handle_T_Isolate_ptr_140_b792d, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::numbers::conversions::{NumberToInt32, NumberToUint32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase, WeakFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsJSArrayBuffer, IsJSBoundFunction, IsJSDeferredModuleNamespace, IsJSFunction, IsJSGeneratorObject,
    IsJSGlobalProxy, IsJSMapIterator, IsJSObject, IsJSPrimitiveWrapper, IsJSPromise, IsJSPromise_Tagged_HeapObject,
    IsJSProxy, IsJSSetIterator, IsJSWeakRef, IsWasmInstanceObject, IsWasmModuleObject, IsWasmTableObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_collection::{JSMapIterator, JSSetIterator};
use crate::src::objects::js_collection_iterator::{JSCollectionIterator, OrderedHashTableIterator};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_weak_refs::JSWeakRef;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsNull, IsNullOrUndefined, IsUndefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::property_details::NONE;
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::script::{
    Script, Script_Iterator_, Script_OffsetFlag, Script_PositionInfo, script_offset_flag, script_type,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{MakeWeak, Tagged_MaybeObject, Tagged_Object};
use crate::src::objects::union::{
    JSAny, JSCallable, MaybeObject, Union_Smi_HeapNumber_66d4, Union_Symbol_JSReceiver_Undefined, internal_Union_e13b5,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::runtime::runtime_utils::{MakePair, ObjectPair};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::snapshot::{CreateSnapshotDataBlobInternal, Snapshot};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTableObject};

pub unsafe fn Runtime_IterableForEach(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IterableForEach(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IterableForEach(args: Arguments<0>, mut isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let iterable = args.at::<Object>(0);
    let mut callback = args.at::<JSReceiver>(1);
    let int_visitor =
        __RT_impl_Runtime_IterableForEach_Lambda_43 { isolate: &raw mut isolate, callback: &raw mut callback };
    let double_visitor =
        __RT_impl_Runtime_IterableForEach_Lambda_52 { isolate: &raw mut isolate, callback: &raw mut callback };
    let generic_visitor =
        __RT_impl_Runtime_IterableForEach_Lambda_61 { isolate: &raw mut isolate, callback: &raw mut callback };
    if IterableForEach_1_Lambda_Lambda_Lambda(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(iterable),
        int_visitor,
        double_visitor,
        generic_visitor,
        std::ptr::null_mut::<usize>(),
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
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
    pub callback: *mut Handle<JSReceiver>,
}

impl __RT_impl_Runtime_IterableForEach_Lambda_43 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_84c5b::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(FactoryBase::<Factory>::NewNumberFromInt_0(
            Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>,
            val,
        ))];
        !Execution::Call(
            *(*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>(*(*this).callback),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                ),
            ),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut argv)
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
    pub callback: *mut Handle<JSReceiver>,
}

impl __RT_impl_Runtime_IterableForEach_Lambda_52 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_84c5b::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>,
            val,
        ))];
        !Execution::Call(
            *(*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>(*(*this).callback),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                ),
            ),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut argv)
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
    pub callback: *mut Handle<JSReceiver>,
}

impl __RT_impl_Runtime_IterableForEach_Lambda_61 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: DirectHandle<Object>) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle<Object>; 1] = [val];
        !Execution::Call(
            *(*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>(*(*this).callback),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                ),
            ),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut argv)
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugBreakOnBytecode(args, isolate)
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugBreakOnBytecode(args: Arguments<0>, isolate: *mut Isolate) -> ObjectPair {
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Return value can be changed by debugger. Last set value will be used as
    // return value.
    rt::local!(result_scope, ReturnValueScope);
    ReturnValueScope::ctor(result_scope, Isolate::debug(isolate));
    let _result_scope = rt::guard(result_scope);
    Debug::set_return_value(Isolate::debug(isolate), value.internal_op_deref_const_1a7e3());
    // Get the top-most JavaScript frame.
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    if Isolate::debug_execution_mode(isolate) == DebugInfo::kBreakpoints {
        Debug::Break(
            Isolate::debug(isolate),
            JavaScriptStackFrameIterator::frame(it),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
                {
                    let this_1 = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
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
    // Return the handler from the original bytecode array.
    let interpreted_frame = JavaScriptStackFrameIterator::frame(it) as *mut InterpretedFrame;
    if Isolate::debug_execution_mode(isolate) == DebugInfo::kSideEffects {
        let side_effect_check_failed =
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugBreakAtEntry(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugBreakAtEntry(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    // Get the top-most JavaScript frame. This is the debug target function.
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    // Check whether the next JS frame is closer than the last API entry.
    // if yes, then the call to the debug target came from JavaScript. Otherwise,
    // the call to the debug target came from API. Do not break for the latter.
    JavaScriptStackFrameIterator::Advance(it);
    if !JavaScriptStackFrameIterator::done(it)
        && StackFrame::fp(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
            < (*Isolate::thread_local_top(isolate)).last_api_entry_
    {
        Debug::Break(Isolate::debug(isolate), JavaScriptStackFrameIterator::frame(it), function);
        if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
            return Isolate::TerminateExecution(isolate);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        SharedFunctionInfo::GetCode(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            isolate,
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_HandleDebuggerStatement(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HandleDebuggerStatement(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HandleDebuggerStatement(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if Debug::break_points_active(Isolate::debug(isolate)) {
        Debug::HandleDebugBreak(
            Isolate::debug(isolate),
            kIgnoreIfTopFrameBlackboxed,
            EnumSet::<u8, i32> { bits_: 32, _of: std::marker::PhantomData },
        );
        if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
            return Isolate::TerminateExecution(isolate);
        }
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect)
}

pub unsafe fn Runtime_ScheduleBreak(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ScheduleBreak(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ScheduleBreak(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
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
        BreakRightNow(isolate, EnumSet::<u8, i32> { bits_: 128, _of: std::marker::PhantomData });
    }
}

pub unsafe fn AddIteratorInternalProperties_JSMapIterator(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    iterator: DirectHandle<JSMapIterator>,
) -> DirectHandle<ArrayList> {
    let kind: *const i8 = match Map::instance_type(
        HeapObject::map(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    ) {
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => c"keys".as_ptr(),
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
            c"entries".as_ptr()
        }
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => c"values".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    };
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[IteratorHasMore]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
            FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                OrderedHashTableIterator::<JSMapIterator, OrderedHashMap>::internal_HasMore_ca3ce(
                    iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut OrderedHashTableIterator<JSMapIterator, OrderedHashMap>,
                ),
            ),
        ),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[IteratorIndex]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        direct_handle_Object(
            JSCollectionIterator::index(
                iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollectionIterator
            ),
            isolate,
        ),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[IteratorKind]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                kind,
                allocation_type::kYoung,
            ),
        ),
        allocation_type::kYoung,
    );
    result
}

pub unsafe fn AddIteratorInternalProperties_JSSetIterator(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    iterator: DirectHandle<JSSetIterator>,
) -> DirectHandle<ArrayList> {
    let kind: *const i8 = match Map::instance_type(
        HeapObject::map(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    ) {
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => c"keys".as_ptr(),
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
            c"entries".as_ptr()
        }
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => c"values".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    };
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[IteratorHasMore]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
            FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                OrderedHashTableIterator::<JSSetIterator, OrderedHashSet>::internal_HasMore_6730f(
                    iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut OrderedHashTableIterator<JSSetIterator, OrderedHashSet>,
                ),
            ),
        ),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[IteratorIndex]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        direct_handle_Object(
            JSCollectionIterator::index(
                iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollectionIterator
            ),
            isolate,
        ),
        allocation_type::kYoung,
    );
    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
        isolate,
        result,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"[[IteratorKind]]".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                kind,
                allocation_type::kYoung,
            ),
        ),
        allocation_type::kYoung,
    );
    result
}

impl Runtime {
    pub unsafe fn GetInternalProperties(isolate: *mut Isolate, object: DirectHandle<Object>) -> MaybeHandle<JSArray> {
        let mut result = ArrayList::New_Isolate(isolate, (8i32 * 2) as u32, allocation_type::kYoung);
        if IsJSObject(object.internal_op_deref_const_1a7e3()) {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                iter,
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(internal_Cast_T_SourceLocation_520_cef79::<
                    Object,
                    JSObject,
                >(
                    object, SourceLocation::CurrentIfDebug()
                )),
                kStartAtReceiver,
                PrototypeIterator::END_AT_NULL,
            );
            if PrototypeIterator::HasAccess(iter) {
                PrototypeIterator::Advance(iter);
                let mut prototype = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(
                    PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<JSReceiver, Null>>(iter),
                );
                if !PrototypeIterator::IsAtEnd(iter)
                    && PrototypeIterator::HasAccess(iter)
                    && IsJSGlobalProxy(object.internal_op_deref_const_1a7e3())
                {
                    // Skip JSGlobalObject as the [[Prototype]].
                    PrototypeIterator::Advance(iter);
                    prototype = DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(
                        PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<JSReceiver, Null>>(
                            iter,
                        ),
                    );
                }
                if !IsNull(prototype.internal_op_deref_const_1a7e3()) {
                    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                        isolate,
                        result,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                            Factory::NewStringFromStaticChars::<14>(
                                Isolate::factory(isolate),
                                c"[[Prototype]]".as_ptr() as *const [i8; 14],
                                allocation_type::kYoung,
                            ),
                        ),
                        prototype,
                        allocation_type::kYoung,
                    );
                }
            }
        }
        if IsJSBoundFunction(object.internal_op_deref_const_1a7e3()) {
            let function = internal_Cast_T_SourceLocation_520_cef79::<Object, JSBoundFunction>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[TargetFunction]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<JSCallable>(internal_direct_handle_T_Isolate_ptr_140_b792d::<
                    JSCallable,
                >(
                    JSBoundFunction::bound_target_function(
                        function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[BoundThis]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<Union_Smi_HeapNumber_66d4>(
                    internal_direct_handle_T_Isolate_ptr_140_5390d::<Union_Smi_HeapNumber_66d4>(
                        JSBoundFunction::bound_this(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                ),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[BoundArgs]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArrayWithElements(
                    Isolate::factory(isolate),
                    DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(Factory::CopyFixedArray(
                        Isolate::factory(isolate),
                        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                            JSBoundFunction::bound_arguments(
                                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ),
                            isolate,
                        ),
                    )),
                    TERMINAL_FAST_ELEMENTS_KIND,
                    allocation_type::kYoung,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSMapIterator(object.internal_op_deref_const_1a7e3()) {
            let iterator = internal_Cast_T_SourceLocation_520_cef79::<Object, JSMapIterator>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            result = AddIteratorInternalProperties_JSMapIterator(isolate, result, iterator);
        } else if IsJSSetIterator(object.internal_op_deref_const_1a7e3()) {
            let iterator = internal_Cast_T_SourceLocation_520_cef79::<Object, JSSetIterator>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            result = AddIteratorInternalProperties_JSSetIterator(isolate, result, iterator);
        } else if IsJSGeneratorObject(object.internal_op_deref_const_1a7e3()) {
            let generator = internal_Cast_T_SourceLocation_520_cef79::<Object, JSGeneratorObject>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let mut status: *const i8 = c"suspended".as_ptr();
            if JSGeneratorObject::is_closed(generator.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                status = c"closed".as_ptr();
            } else if JSGeneratorObject::is_executing(generator.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                status = c"running".as_ptr();
            }
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[GeneratorState]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        status,
                        allocation_type::kYoung,
                    ),
                ),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[GeneratorFunction]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<JSFunction>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                    JSFunction,
                >(
                    JSGeneratorObject::function(generator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[GeneratorReceiver]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    JSGeneratorObject::receiver(generator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSPromise(object.internal_op_deref_const_1a7e3()) {
            let promise =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSPromise>(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[PromiseState]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        JSPromise::Status(JSPromise::status(
                            promise.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )),
                        allocation_type::kYoung,
                    ),
                ),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[PromiseResult]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                if JSPromise::status(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == Promise::kPending
                {
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                } else {
                    direct_handle_Object(
                        JSPromise::result(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    )
                },
                allocation_type::kYoung,
            );
        } else if IsJSProxy(object.internal_op_deref_const_1a7e3()) {
            let js_proxy =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSProxy>(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[Handler]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(
                    internal_direct_handle_T_Isolate_ptr_140_b792d::<internal_Union_e13b5<JSReceiver, Null>>(
                        JSProxy::handler(js_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                ),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[Target]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(
                    internal_direct_handle_T_Isolate_ptr_140_b792d::<internal_Union_e13b5<JSReceiver, Null>>(
                        JSProxy::target(js_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                ),
                allocation_type::kYoung,
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[IsRevoked]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
                    FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        JSProxy::IsRevoked(js_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    ),
                ),
                allocation_type::kYoung,
            );
        } else if IsJSPrimitiveWrapper(object.internal_op_deref_const_1a7e3()) {
            let js_value = internal_Cast_T_SourceLocation_520_cef79::<Object, JSPrimitiveWrapper>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[PrimitiveValue]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                    JSPrimitiveWrapper::value(js_value.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                )),
                allocation_type::kYoung,
            );
        } else if IsJSWeakRef(object.internal_op_deref_const_1a7e3()) {
            let js_weak_ref =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSWeakRef>(object, SourceLocation::CurrentIfDebug());
            result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                isolate,
                result,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[WeakRefTarget]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<Union_Symbol_JSReceiver_Undefined>(
                    internal_direct_handle_T_Isolate_ptr_140_b792d::<Union_Symbol_JSReceiver_Undefined>(
                        JSWeakRef::target(js_weak_ref.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                ),
                allocation_type::kYoung,
            );
        } else if IsJSDeferredModuleNamespace(object.internal_op_deref_const_1a7e3()) {
            let ns = internal_Cast_T_SourceLocation_520_cef79::<Object, JSDeferredModuleNamespace>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let mut status: *const i8 = std::ptr::null::<i8>();
            match Module::status(
                JSModuleNamespace::module(
                    ns.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSModuleNamespace
                )
                .op_arrow(),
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
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[ModuleStatus]]".as_ptr(),
                        allocation_type::kYoung,
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        status,
                        allocation_type::kYoung,
                    ),
                ),
                allocation_type::kYoung,
            );
        } else if IsJSArrayBuffer(object.internal_op_deref_const_1a7e3()) {
            let js_array_buffer = internal_Cast_T_SourceLocation_520_cef79::<Object, JSArrayBuffer>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            if JSArrayBuffer::was_detached(js_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                // Mark a detached JSArrayBuffer and such and don't even try to
                // create views for it, since the TypedArray constructors will
                // throw a TypeError when the underlying buffer is detached.
                result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                    isolate,
                    result,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"[[IsDetached]]".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    ),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(
                        FactoryBase::<Factory>::internal_true_value_175bd(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    allocation_type::kYoung,
                );
            } else {
                let byte_length =
                    JSArrayBuffer::byte_length(js_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                const { assert!(JSTypedArray::kMaxByteLength == JSArrayBuffer::kMaxByteLength) };
                {
                    let mut t_1 = rt::room!([tuple_const_i8_ptr_a2e1; 4]);
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_ExternalArrayType_ref_i32_ref_617::<14>(
                            c"[[Int8Array]]".as_ptr() as *const [i8; 14],
                            kExternalInt8Array,
                            1,
                        );
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1).add(1) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_ExternalArrayType_ref_i32_ref_617::<15>(
                            c"[[Uint8Array]]".as_ptr() as *const [i8; 15],
                            kExternalUint8Array,
                            1,
                        );
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1).add(2) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_ExternalArrayType_ref_i32_ref_617::<15>(
                            c"[[Int16Array]]".as_ptr() as *const [i8; 15],
                            kExternalInt16Array,
                            2,
                        );
                    *(&raw mut t_1 as *mut tuple_const_i8_ptr_a2e1).add(3) =
                        tuple_const_i8_ptr_a2e1::new_i8_array_ref_ExternalArrayType_ref_i32_ref_617::<15>(
                            c"[[Int32Array]]".as_ptr() as *const [i8; 15],
                            kExternalInt32Array,
                            4,
                        );
                    let range_1 = initializer_list::<tuple_const_i8_ptr_a2e1> {
                        __begin_: &raw mut t_1 as *const tuple_const_i8_ptr_a2e1,
                        __size_: 4,
                    };
                    for at_1 in rt::each(range_1.begin(), range_1.end()) {
                        let mut parts = *at_1;
                        let name = get_0_const_i8_ptr_2df6(&raw mut parts);
                        let type_ = get_1_const_i8_ptr_e7c7(&raw mut parts);
                        let elem_size = get_2_const_i8_ptr_108f(&raw mut parts);
                        if rt::rem(byte_length, *elem_size) != 0 {
                            continue;
                        }
                        let length: usize = rt::div(byte_length, *elem_size);
                        result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                            isolate,
                            result,
                            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    *name,
                                    allocation_type::kYoung,
                                ),
                            ),
                            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSTypedArray>(Factory::NewJSTypedArray(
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
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"[[ArrayBufferByteLength]]".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    ),
                    DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromSize_0(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            byte_length,
                        ),
                    ),
                    allocation_type::kYoung,
                );
                let mut backing_store = JSArrayBuffer::GetBackingStore(
                    js_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                );
                let _backing_store = rt::guard(&raw mut backing_store);
                let array_buffer_data: DirectHandle<Object> = if backing_store.__Cr_to_bool_const_8afed() {
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromUint::<0>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            BackingStore::id(backing_store.op_arrow()),
                        ),
                    )
                } else {
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                };
                result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                    isolate,
                    result,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"[[ArrayBufferData]]".as_ptr(),
                            allocation_type::kYoung,
                        ),
                    ),
                    array_buffer_data,
                    allocation_type::kYoung,
                );
                let memory_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_array_buffer_wasm_memory_symbol_5cf2d(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
                let memory_object =
                    DirectHandle::<Object>::internal_new_T_674_f08ef(JSReceiver::GetDataProperty_Isolate_ptr(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(js_array_buffer),
                        DirectHandle::<Name>::new_T_669::<Symbol>(memory_symbol),
                        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                    ));
                if !IsUndefined(memory_object.internal_op_deref_const_1a7e3()) {
                    result = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
                        isolate,
                        result,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                c"[[WebAssemblyMemory]]".as_ptr(),
                                allocation_type::kYoung,
                            ),
                        ),
                        memory_object,
                        allocation_type::kYoung,
                    );
                }
            }
        } else if IsWasmInstanceObject(object.internal_op_deref_const_1a7e3()) {
            result = AddWasmInstanceObjectInternalProperties(
                isolate,
                result,
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmInstanceObject>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else if IsWasmModuleObject(object.internal_op_deref_const_1a7e3()) {
            result = AddWasmModuleObjectInternalProperties(
                isolate,
                result,
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmModuleObject>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else if IsWasmTableObject(object.internal_op_deref_const_1a7e3()) {
            result = AddWasmTableObjectInternalProperties(
                isolate,
                result,
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmTableObject>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        MaybeHandle::<JSArray>::new_T_39::<JSArray>(Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(ArrayList::ToFixedArray(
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetGeneratorScopeCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetGeneratorScopeCount(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSGeneratorObject(args.op_index(0)) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // Check arguments.
    let gen_ = args.at::<JSGeneratorObject>(0);
    // Only inspect suspended generator scopes.
    if !JSGeneratorObject::is_suspended(gen_.internal_op_arrow_const_e867b().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // Count the visible scopes.
    let mut n: i32 = 0;
    {
        rt::local!(it, ScopeIterator);
        ScopeIterator::ctor_Handle_JSGeneratorObject(it, isolate, gen_);
        let _it = rt::guard(it);
        while !ScopeIterator::Done(it) {
            n = n.wrapping_add(1);
            ScopeIterator::Next(it);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(n).base)
}

pub unsafe fn Runtime_GetGeneratorScopeDetails(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetGeneratorScopeDetails(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetGeneratorScopeDetails(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSGeneratorObject(args.op_index(0)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Check arguments.
    let gen_ = args.at::<JSGeneratorObject>(0);
    let index = NumberToInt32(args.op_index(1));
    // Only inspect suspended generator scopes.
    if !JSGeneratorObject::is_suspended(gen_.internal_op_arrow_const_e867b().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Find the requested scope.
    let mut n: i32 = 0;
    rt::local!(it, ScopeIterator);
    ScopeIterator::ctor_Handle_JSGeneratorObject(it, isolate, gen_);
    let _it = rt::guard(it);
    while !ScopeIterator::Done(it) && n < index {
        n = n.wrapping_add(1);
        ScopeIterator::Next(it);
    }
    if ScopeIterator::Done(it) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ScopeIterator::MaterializeScopeDetails(it).internal_op_deref_const_6bcd5().base.base,
    )
}

pub unsafe fn SetScopeVariableValue(
    it: *mut ScopeIterator,
    index: i32,
    variable_name: Handle<String_>,
    new_value: DirectHandle<Object>,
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

/// Change variable value in closure or local scope
/// args[0]: number or JsFunction: break id or function
/// args[1]: number: scope index
/// args[2]: string: variable name
/// args[3]: object: new value
///
/// Return true if success and false otherwise
pub unsafe fn Runtime_SetGeneratorScopeVariableValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Change variable value in closure or local scope
    // args[0]: number or JsFunction: break id or function
    // args[1]: number: scope index
    // args[2]: string: variable name
    // args[3]: object: new value
    //
    // Return true if success and false otherwise
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetGeneratorScopeVariableValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetGeneratorScopeVariableValue(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let gen_ = args.at::<JSGeneratorObject>(0);
    let index = NumberToInt32(args.op_index(1));
    let variable_name = args.at::<String_>(2);
    let new_value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
    rt::local!(it, ScopeIterator);
    ScopeIterator::ctor_Handle_JSGeneratorObject(it, isolate, gen_);
    let _it = rt::guard(it);
    let res = SetScopeVariableValue(it, index, variable_name, new_value);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(res).base.base.base)
}

pub unsafe fn Runtime_GetBreakLocations(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetBreakLocations(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetBreakLocations(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!(Debug::is_active(Isolate::debug(isolate)), V8_Fatal, c"isolate->debug()->is_active()");
    let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::shared(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    // Find the number of break points
    let break_locations = Debug::GetSourceBreakLocations(isolate, shared);
    if IsUndefined(break_locations.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Return array as JS array
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                FixedArray,
            >(
                break_locations,
                SourceLocation::CurrentIfDebug(),
            )),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

/// Returns the state of break on exceptions
/// args[0]: boolean indicating uncaught exceptions
pub unsafe fn Runtime_IsBreakOnException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Returns the state of break on exceptions
    // args[0]: boolean indicating uncaught exceptions
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsBreakOnException(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsBreakOnException(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let type_arg = NumberToUint32(args.op_index(0));
    let type_ = type_arg;
    let result = Debug::IsBreakOnException(Isolate::debug(isolate), type_);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result as i32).base)
}

/// Clear all stepping set by PrepareStep.
pub unsafe fn Runtime_ClearStepping(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Clear all stepping set by PrepareStep.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ClearStepping(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ClearStepping(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugGetLoadedScriptIds(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugGetLoadedScriptIds(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let instances: DirectHandle<FixedArray> = {
        rt::local!(debug_scope, DebugScope);
        DebugScope::ctor(debug_scope, Isolate::debug(isolate));
        let _debug_scope = rt::guard(debug_scope);
        // Fill the script objects.
        Debug::GetLoadedScripts(Isolate::debug(isolate))
    };
    // Convert the script objects to proper JS objects.
    let instances_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        instances.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..instances_len {
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    instances.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            instances.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            Smi::FromInt(Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
        );
    }
    // Return result as a JS array.
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(instances),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_FunctionGetInferredName(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionGetInferredName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionGetInferredName(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let f = args.op_index(0);
    if IsJSFunction(f) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::inferred_name(
                JSFunction::shared(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        f,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            )
            .base
            .base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base)
}

/// Performs a GC.
/// Presently, it only does a full GC.
pub unsafe fn Runtime_CollectGarbage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Performs a GC.
    // Presently, it only does a full GC.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CollectGarbage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CollectGarbage(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Heap::PreciseCollectAllGarbage(
        Isolate::heap(isolate),
        <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
        garbage_collection_reason::kRuntime,
        kNoGCCallbackFlags,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ScriptLinePosition(isolate: *mut Isolate, script: DirectHandle<Script>, int_line: i32) -> i32 {
    if int_line < 0 {
        return -1;
    }
    let line = int_line as u32;
    if Script::type_(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == script_type::kWasm {
        // Wasm positions are relative to the start of the module.
        return 0;
    }
    Script::InitLineEnds(isolate, script);
    let line_ends_array = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, FixedArray>, FixedArray>(
        Script::line_ends(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let line_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        line_ends_array.op_arrow() as *const FixedArrayBase,
    ));
    if line == 0 {
        return 0;
    }
    // If line == line_count, we return the first position beyond the last line.
    if line > line_count {
        return -1;
    }
    Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
        line_ends_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
        line.wrapping_sub(1),
    ))
    .wrapping_add(1)
}

pub unsafe fn ScriptLinePositionWithOffset(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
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
    let total_line = info.line.wrapping_add(line);
    ScriptLinePosition(isolate, script, total_line)
}

pub unsafe fn GetJSPositionInfo(
    script: DirectHandle<Script>,
    position: i32,
    offset_flag: Script_OffsetFlag,
    isolate: *mut Isolate,
) -> DirectHandle<Object> {
    let mut info = Script_PositionInfo::new();
    if !Script::GetPositionInfo_DirectHandle_Script(script, position, &raw mut info, offset_flag) {
        return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    let is_wasm_script =
        Script::type_(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == script_type::kWasm;
    let sourceText = DirectHandle::<String_>::internal_new_T_674_f08ef(if is_wasm_script {
        Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_empty_string_2ea47(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    } else {
        Factory::NewSubString_String__Handle(
            Isolate::factory(isolate),
            internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            info.line_start as u32,
            info.line_end as u32,
        )
    });
    let jsinfo = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_script_string_09231(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<Script>(script),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_position_string_afb88(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(position), isolate)),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_line_string_952cb(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(info.line), isolate)),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_column_string_be5c6(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(info.column), isolate)),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        jsinfo,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_sourceText_string_10a13(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::new_T_669::<String_>(sourceText),
        NONE,
    );
    DirectHandle::<Object>::new_T_669::<JSObject>(jsinfo)
}

pub unsafe fn ScriptLocationFromLine(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
    opt_line: DirectHandle<Object>,
    opt_column: DirectHandle<Object>,
    offset: i32,
) -> DirectHandle<Object> {
    // Line and column are possibly undefined and we need to handle these cases,
    // additionally subtracting corresponding offsets.

    let mut line: i32 = 0;
    if !IsNullOrUndefined(opt_line.internal_op_deref_const_1a7e3()) {
        rt::check!(IsNumber(opt_line.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*opt_line)");
        line = NumberToInt32(opt_line.internal_op_deref_const_1a7e3())
            .wrapping_sub(Script::line_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    }
    let mut column: i32 = 0;
    if !IsNullOrUndefined(opt_column.internal_op_deref_const_1a7e3()) {
        rt::check!(IsNumber(opt_column.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*opt_column)");
        column = NumberToInt32(opt_column.internal_op_deref_const_1a7e3());
        if line == 0 {
            column = column
                .wrapping_sub(Script::column_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
        }
    }
    let line_position = ScriptLinePositionWithOffset(isolate, script, line, offset);
    if line_position < 0 || column < 0 {
        return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    GetJSPositionInfo(script, line_position.wrapping_add(column), script_offset_flag::kNoOffset, isolate)
}

/// Slow traversal over all scripts on the heap.
pub unsafe fn GetScriptById(isolate: *mut Isolate, needle: i32, result: *mut DirectHandle<Script>) -> bool {
    rt::local!(iterator, Script_Iterator_);
    Script_Iterator_::ctor(iterator, isolate);
    let mut script = Script_Iterator_::Next(iterator);
    while !script.base.is_null() {
        if Script::id(script.op_arrow()) == needle {
            *result = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(script, isolate);
            return true;
        }
        script = Script_Iterator_::Next(iterator);
    }
    false
}

/// TODO(5530): Rename once conflicting function has been deleted.
pub unsafe fn Runtime_ScriptLocationFromLine2(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(5530): Rename once conflicting function has been deleted.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ScriptLocationFromLine2(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ScriptLocationFromLine2(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scriptid = NumberToInt32(args.op_index(0));
    let opt_line = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let opt_column = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let offset = NumberToInt32(args.op_index(3));
    let mut script = DirectHandle::<Script>::new();
    rt::check!(
        GetScriptById(isolate, scriptid, &raw mut script),
        V8_Fatal,
        c"GetScriptById(isolate, scriptid, &script)"
    );
    ScriptLocationFromLine(isolate, script, opt_line, opt_column, offset).internal_op_deref_const_1a7e3()
}

/// On function call, depending on circumstances, prepare for stepping in,
/// or perform a side effect check.
pub unsafe fn Runtime_DebugOnFunctionCall(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // On function call, depending on circumstances, prepare for stepping in,
    // or perform a side effect check.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugOnFunctionCall(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugOnFunctionCall(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let receiver = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        // Ensure that the callee will perform debug check on function call too.
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Debug::DeoptimizeFunction(Isolate::debug(isolate), shared);
        if Isolate::debug_execution_mode(isolate) == DebugInfo::kSideEffects {
            // Side-effect free evaluation always runs with breaks disabled, so
            // there is no need to prepare stepping, even if stepping or a pause on
            // the next function call was requested before the evaluation started.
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

/// Set one shot breakpoints for the suspended generator object.
pub unsafe fn Runtime_DebugPrepareStepInSuspendedGenerator(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Set one shot breakpoints for the suspended generator object.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrepareStepInSuspendedGenerator(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrepareStepInSuspendedGenerator(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Debug::PrepareStepInSuspendedGenerator(Isolate::debug(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn MakeRangeObject(isolate: *mut Isolate, range: *const CoverageBlock) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let start_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"start".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ));
    let end_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> { __data_: c"end".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ));
    let count_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"count".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ));
    let range_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        range_obj,
        DirectHandle::<Name>::new_T_669::<String_>(start_string),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, (*range).start),
        ),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        range_obj,
        DirectHandle::<Name>::new_T_669::<String_>(end_string),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, (*range).end),
        ),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        range_obj,
        DirectHandle::<Name>::new_T_669::<String_>(count_string),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromUint::<0>(factory as *mut FactoryBase<Factory>, (*range).count),
        ),
        NONE,
    );
    range_obj
}

pub unsafe fn Runtime_DebugCollectCoverage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugCollectCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugCollectCoverage(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Collect coverage data.
    let mut coverage = unique_ptr_Coverage::new_157();
    let _coverage = rt::guard(&raw mut coverage);
    if Isolate::is_best_effort_code_coverage(isolate) {
        unique_ptr_Coverage::op_assign_unique_ptr_Coverage_ref(
            &raw mut coverage,
            &mut rt::scoped(Coverage::CollectBestEffort(isolate)).0,
        );
    } else {
        unique_ptr_Coverage::op_assign_unique_ptr_Coverage_ref(
            &raw mut coverage,
            &mut rt::scoped(Coverage::CollectPrecise(isolate)).0,
        );
    }
    let factory = Isolate::factory(isolate);
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = vector_CoverageScript::size(coverage.op_arrow() as *const vector_CoverageScript) as i32;
    // Prepare property keys.
    let scripts_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            num_scripts as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let script_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_script_string_09231(factory as *mut FactoryBase<Factory>),
    );
    for i in 0..num_scripts {
        let script_data =
            vector_CoverageScript::__Cr_at_usize_ca7ed(coverage.op_arrow() as *mut vector_CoverageScript, i as usize)
                as *const CoverageScript;
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let mut ranges = vector_CoverageBlock::new();
        let _ranges = rt::guard(&raw mut ranges);
        let num_functions = vector_CoverageFunction::size(&raw const (*script_data).functions) as i32;
        for j in 0..num_functions {
            let function_data =
                vector_CoverageFunction::op_index_const(&raw const (*script_data).functions, j as usize);
            vector_CoverageBlock::emplace_back_i32_ref_i32_ref_u32_ref_1091(
                &raw mut ranges,
                (*function_data).start,
                (*function_data).end,
                (*function_data).count,
            );
            let mut k: usize = 0;
            while k < vector_CoverageBlock::size(&raw const (*function_data).blocks) {
                let block_data = vector_CoverageBlock::op_index_const(&raw const (*function_data).blocks, k);
                vector_CoverageBlock::emplace_back_i32_ref_i32_ref_u32_ref_1091(
                    &raw mut ranges,
                    (*block_data).start,
                    (*block_data).end,
                    (*block_data).count,
                );
                k = k.wrapping_add(1);
            }
        }
        let num_ranges = vector_CoverageBlock::size(&raw const ranges) as i32;
        let ranges_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                num_ranges as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        for j in 0..num_ranges {
            let range_object = MakeRangeObject(isolate, vector_CoverageBlock::op_index(&raw mut ranges, j as usize));
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                ranges_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                j as u32,
                Tagged_Object::new_TaggedImpl_1_usize(range_object.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        let script_obj = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(ranges_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(script_obj),
            DirectHandle::<Name>::new_T_669::<String_>(script_string),
            DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<String_, Undefined>>(
                internal_direct_handle_T_Isolate_ptr_140_b792d::<internal_Union_e13b5<String_, Undefined>>(
                    Script::source((*script_data).script.internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ),
            ),
            NONE,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            scripts_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            Tagged_Object::new_TaggedImpl_1_usize(script_obj.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(scripts_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_DebugCollectWasmCoverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugCollectWasmCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugCollectWasmCoverage(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Collect Wasm coverage data.
    let mut coverage = Coverage::CollectWasmData(isolate);
    let _coverage = rt::guard(&raw mut coverage);
    let factory = Isolate::factory(isolate);
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = vector_CoverageScript::size(coverage.op_arrow() as *const vector_CoverageScript) as i32;
    let scripts_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            num_scripts as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    for i in 0..num_scripts {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let script_data =
            vector_CoverageScript::__Cr_at_usize_ca7ed(coverage.op_arrow() as *mut vector_CoverageScript, i as usize)
                as *const CoverageScript;
        let script = (*script_data).script;
        let mut native_module = Script::wasm_native_module(script.internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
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
            let function_index = ((*module).num_imported_functions as i32).wrapping_add(j);
            let function_start_offset =
                (*vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize))
                    .code
                    .offset();
            let function_data =
                vector_CoverageFunction::op_index_const(&raw const (*script_data).functions, j as usize);
            let mut k: usize = 0;
            while k < vector_CoverageBlock::size(&raw const (*function_data).blocks) {
                let block_data = vector_CoverageBlock::op_index_const(&raw const (*function_data).blocks, k);
                vector_CoverageBlock::emplace_back_u32_u32_u32_ref(
                    &raw mut ranges,
                    function_start_offset.wrapping_sub(code_start as u32).wrapping_add((*block_data).start as u32),
                    function_start_offset.wrapping_sub(code_start as u32).wrapping_add((*block_data).end as u32),
                    (*block_data).count,
                );
                k = k.wrapping_add(1);
            }
        }
        let num_ranges = vector_CoverageBlock::size(&raw const ranges) as i32;
        let ranges_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                num_ranges as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        for j in 0..num_ranges {
            let range_object = MakeRangeObject(isolate, vector_CoverageBlock::op_index(&raw mut ranges, j as usize));
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                ranges_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                j as u32,
                Tagged_Object::new_TaggedImpl_1_usize(range_object.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        let ranges_obj = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(ranges_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        ));
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            scripts_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            Tagged_Object::new_TaggedImpl_1_usize(ranges_obj.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(scripts_array),
            PACKED_ELEMENTS,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_DebugTogglePreciseCoverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugTogglePreciseCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugTogglePreciseCoverage(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let enable = Boolean::ToBool(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Boolean>(
            args.op_index(0),
            SourceLocation::CurrentIfDebug(),
        )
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugToggleBlockCoverage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugToggleBlockCoverage(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let enable = Boolean::ToBool(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Boolean>(
            args.op_index(0),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
        isolate,
    );
    Coverage::SelectMode(isolate, if enable { coverage_mode::kBlockCount } else { coverage_mode::kBestEffort });
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IncBlockCounter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IncBlockCounter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IncBlockCounter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Never called. See the IncBlockCounter builtin instead.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_DebugAsyncFunctionSuspended(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugAsyncFunctionSuspended(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugAsyncFunctionSuspended(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(0));
    let outer_promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(args.at::<JSPromise>(1));
    let reject_handler = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(2));
    let generator = DirectHandle::<JSGeneratorObject>::internal_new_T_674_f08ef(args.at::<JSGeneratorObject>(3));
    // Allocate the throwaway promise and fire the appropriate init
    // hook for the throwaway promise (passing the {promise} as its
    // parent).
    let throwaway = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromiseWithoutHook(
        Isolate::factory(isolate),
    ));
    let kSkipFrameCount: i32 = 1;
    Isolate::OnAsyncFunctionSuspended(isolate, throwaway, promise, kSkipFrameCount);
    // The Promise will be thrown away and not handled, but it
    // shouldn't trigger unhandled reject events as its work is done
    JSPromise::set_has_handler(throwaway.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    // Enable proper debug support for promises.
    if Debug::is_active(Isolate::debug(isolate)) {
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSFunction>(reject_handler),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_promise_forwarding_handler_symbol_3ab2a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(
                FactoryBase::<Factory>::internal_true_value_175bd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Check();
        // Mark the dependency to {outer_promise} in case the {throwaway}
        // Promise is found on the Promise stack
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSPromise>(throwaway),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_promise_handled_by_symbol_0eee2(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSPromise>(outer_promise),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Check();
        let awaited_by_holder = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
            ),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            awaited_by_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            0,
            Tagged_MaybeObject::internal_new_T_674_249b7::<JSGeneratorObject>(MakeWeak::<JSGeneratorObject>(
                generator.internal_op_deref_const_6bcd5(),
            )),
            kDefaultMode,
        );
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSPromise>(promise),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_promise_awaited_by_symbol_16c22(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<WeakFixedArray>(awaited_by_holder),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Check();
    }
    Tagged_Object::new_TaggedImpl_1_usize(throwaway.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_DebugPromiseThen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DebugPromiseThen(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPromiseThen(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if IsJSPromise_Tagged_HeapObject(promise.internal_op_deref_const_6bcd5().base) {
        Isolate::OnPromiseThen(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSPromise>(
                promise,
                SourceLocation::CurrentIfDebug(),
            ),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_ProfileCreateSnapshotDataBlob(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ProfileCreateSnapshotDataBlob(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ProfileCreateSnapshotDataBlob(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Used only by the test/memory/Memory.json benchmark. This creates a snapshot
    // blob and outputs various statistics around it.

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

/// We use this flag to tell the serializer not to finalize/seal RO space -
/// this already happened after deserializing the main Isolate.
pub const __RT_impl_Runtime_ProfileCreateSnapshotDataBlob_kSerializerFlags: Flags<u32> =
    Flags::<u32, u32> { mask_: Snapshot::kAllowActiveIsolateForTesting, _of: std::marker::PhantomData };
