// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-debug.cc

use crate::instance_types;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_maybe::just_move;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_snapshot::FunctionCodeHandling;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrCoverage, shared_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleExternalArrayType;
use crate::lib::vector::{VectorCoverageBlock, VectorCoverageFunction, VectorCoverageScript, VectorWasmFunction};
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{Flags, FlagsFooEnum};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of_array_ref;
use crate::src::builtins::builtins_iterator::iterable_for_each_allow_js_execution;
use crate::src::builtins::builtins_math::{Call, Call_2};
use crate::src::common::globals::{
    AllocationHint, AllocationType, ArgumentsType, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT8_ARRAY, GarbageCollectionReason, NewJSObjectType, ShouldThrow, StoreOrigin, WhereToStart,
};
use crate::src::debug::debug::{Debug, DebugScope, ExceptionBreakType, IgnoreBreakMode, ReturnValueScope, StepAction};
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock, CoverageScript};
use crate::src::debug::debug_interface::{BreakReason, break_right_now};
use crate::src::debug::debug_scopes::ScopeIterator;
use crate::src::debug::debug_wasm_objects::{
    add_wasm_instance_object_internal_properties, add_wasm_module_object_internal_properties,
    add_wasm_table_object_internal_properties,
};
use crate::src::debug::interface_types::CoverageMode;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{InterpretedFrame, JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame};
use crate::src::execution::isolate::{Isolate, disable_embedded_blob_refcounting, free_current_embedded_blob};
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::conversions::{number_to_int32, number_to_uint32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::debug_objects::ExecutionMode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_js_array_buffer, is_js_bound_function, is_js_deferred_module_namespace, is_js_function,
    is_js_generator_object, is_js_global_proxy, is_js_map_iterator, is_js_object, is_js_primitive_wrapper,
    is_js_promise, is_js_promise_heap_object, is_js_proxy, is_js_set_iterator, is_js_weak_ref, is_wasm_instance_object,
    is_wasm_module_object, is_wasm_table_object,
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
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ModuleStatus};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::oddball_predicates::{
    is_exception_hole_object, is_null_object, is_null_or_undefined, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::{
    GetEmpty, HashTableStartIndex, NumberOfBuckets, NumberOfDeletedElements, NumberOfElements, OrderedHashMap,
    OrderedHashSet, OrderedHashTable,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{
    Tagged, TaggedJSPrototype, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedSmiUnionFixedArray, TaggedStringUnion,
    TaggedUnion, make_weak,
};
use crate::src::objects::union::{
    Union, UnionHeapNumberBigInt, UnionHeapNumberSourceTextModule, UnionHeapObject, UnionJSFunctionJSBoundFunction,
    UnionJSReceiver,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::runtime::runtime_utils::{ObjectPair, make_pair};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::snapshot::{Snapshot, create_snapshot_data_blob_internal};
use crate::src::utils::utils::print_f;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTableObject};

pub unsafe fn runtime_iterable_for_each(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_iterable_for_each_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_iterable_for_each_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    mut isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let iterable = args.at::<Object>(0);
    let mut callback = args.at::<JSReceiver>(1);
    let int_visitor = RuntimeIterableForEachImplClosure_3 { isolate: &raw mut isolate, callback: &raw mut callback };
    let double_visitor = RuntimeIterableForEachImplClosure { isolate: &raw mut isolate, callback: &raw mut callback };
    let generic_visitor =
        RuntimeIterableForEachImplClosure_2 { isolate: &raw mut isolate, callback: &raw mut callback };
    if iterable_for_each_allow_js_execution(
        isolate,
        DirectHandle::<Object>::from_handle(iterable),
        int_visitor,
        double_visitor,
        generic_visitor,
        std::ptr::null_mut::<usize>(),
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
    )
    .is_null()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeIterableForEachImplClosure_3 {
    pub isolate: *mut *mut Isolate,
    pub callback: *mut Handle<JSReceiver>,
}

impl RuntimeIterableForEachImplClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle<Object>; 1] =
            [DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>,
                val,
            ))];
        !Execution::call(
            *(*this).isolate,
            DirectHandle::<Object>::from_handle_js_receiver(*(*this).callback),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                *(*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut argv).to_object_direct_handle_vector(),
        )
        .base
        .is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeIterableForEachImplClosure {
    pub isolate: *mut *mut Isolate,
    pub callback: *mut Handle<JSReceiver>,
}

impl RuntimeIterableForEachImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle<Object>; 1] =
            [DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>,
                val,
            ))];
        !Execution::call(
            *(*this).isolate,
            DirectHandle::<Object>::from_handle_js_receiver(*(*this).callback),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                *(*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut argv).to_object_direct_handle_vector(),
        )
        .base
        .is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeIterableForEachImplClosure_2 {
    pub isolate: *mut *mut Isolate,
    pub callback: *mut Handle<JSReceiver>,
}

impl RuntimeIterableForEachImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: DirectHandle<Object>) -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(*(*this).isolate));
        let mut argv: [DirectHandle<Object>; 1] = [val];
        !Execution::call(
            *(*this).isolate,
            DirectHandle::<Object>::from_handle_js_receiver(*(*this).callback),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                *(*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut argv).to_object_direct_handle_vector(),
        )
        .base
        .is_null()
    }
}

impl Call for RuntimeIterableForEachImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: f64) -> bool { RuntimeIterableForEachImplClosure::call(this, val) }
}

impl Call_2 for RuntimeIterableForEachImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: DirectHandle<Object>) -> bool {
        RuntimeIterableForEachImplClosure_2::call(this, val)
    }
}

pub unsafe fn runtime_debug_break_on_bytecode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> ObjectPair {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_break_on_bytecode_impl(args, isolate)
}

#[inline(always)]
pub unsafe fn runtime_debug_break_on_bytecode_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> ObjectPair {
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Return value can be changed by debugger. Last set value will be used as
    // return value.
    rt::object!(result_scope = ReturnValueScope::construct(Isolate::debug(isolate)));
    Debug::set_return_value(Isolate::debug(isolate), value.deref_object());
    // Get the top-most JavaScript frame.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    if matches!(Isolate::debug_execution_mode(isolate), ExecutionMode::Breakpoints) {
        Debug::break_(
            Isolate::debug(isolate),
            JavaScriptStackFrameIterator::frame(it),
            direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                {
                    let object = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                    JavaScriptFrame::function(object)
                },
                isolate,
            ),
        );
    }
    // If the user requested to restart a frame, there is no need
    // to get the return value or check the bytecode for side-effects.
    if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
        let exception = Isolate::terminate_execution(isolate);
        return make_pair(exception, TaggedObject::from_tagged_impl(Smi::from_int(Bytecode::Illegal as i32).base));
    }
    // Return the handler from the original bytecode array.
    let interpreted_frame = JavaScriptStackFrameIterator::frame(it) as *mut InterpretedFrame;
    if matches!(Isolate::debug_execution_mode(isolate), ExecutionMode::SideEffects) {
        let side_effect_check_failed =
            !Debug::perform_side_effect_check_at_bytecode(Isolate::debug(isolate), interpreted_frame);
        if side_effect_check_failed {
            return make_pair(
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base),
                TaggedObject::from_tagged_impl(Smi::from_int(Bytecode::Illegal as i32).base),
            );
        }
    }
    let interrupt_object = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
    if is_exception_hole_object(interrupt_object) {
        return make_pair(
            interrupt_object,
            TaggedObject::from_tagged_impl(Smi::from_int(Bytecode::Illegal as i32).base),
        );
    }
    // Make sure to only access these objects after the side effect check and
    // interrupt handling, as both can allocate or modify debugger state.
    let bytecode_array = InterpretedFrame::get_original_bytecode_array(interpreted_frame);
    let bytecode_offset: i32 = InterpretedFrame::get_bytecode_offset(interpreted_frame);
    let bytecode = Bytecodes::from_byte(BytecodeArray::get(bytecode_array.arrow(), bytecode_offset));
    if Bytecodes::returns(bytecode) {
        // If we are returning (or suspending), reset the bytecode array on the
        // interpreted stack frame to the non-debug variant so that the interpreter
        // entry trampoline sees the return/suspend bytecode rather than the
        // DebugBreak.
        InterpretedFrame::patch_bytecode_array(interpreted_frame, bytecode_array);
    }
    make_pair(
        Debug::return_value(Isolate::debug(isolate)),
        TaggedObject::from_tagged_impl(Smi::from_int(bytecode as i32).base),
    )
}

pub unsafe fn runtime_debug_break_at_entry(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_break_at_entry_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_break_at_entry_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    // Get the top-most JavaScript frame. This is the debug target function.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    // Check whether the next JS frame is closer than the last API entry.
    // if yes, then the call to the debug target came from JavaScript. Otherwise,
    // the call to the debug target came from API. Do not break for the latter.
    JavaScriptStackFrameIterator::advance(it);
    if !JavaScriptStackFrameIterator::done(it)
        && StackFrame::fp(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
            < (*Isolate::thread_local_top(isolate)).last_api_entry
    {
        Debug::break_(Isolate::debug(isolate), JavaScriptStackFrameIterator::frame(it), function);
        if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
            return Isolate::terminate_execution(isolate);
        }
    }
    TaggedObject::from_tagged_impl(
        SharedFunctionInfo::get_code(JSFunction::shared(function.arrow().arrow().arrow()).arrow(), isolate).base.base,
    )
}

pub unsafe fn runtime_handle_debugger_statement(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_handle_debugger_statement_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_handle_debugger_statement_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if Debug::break_points_active(Isolate::debug(isolate)) {
        Debug::handle_debug_break(
            Isolate::debug(isolate),
            IgnoreBreakMode::IgnoreIfTopFrameBlackboxed,
            EnumSet::<BreakReason, i32> { bits: 32, _of: std::marker::PhantomData },
        );
        if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
            return Isolate::terminate_execution(isolate);
        }
    }
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect)
}

pub unsafe fn runtime_schedule_break(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_schedule_break_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_schedule_break_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    Isolate::request_interrupt(
        isolate,
        RuntimeScheduleBreakImplClosure::to_fn(&RuntimeScheduleBreakImplClosure { _empty: 0 }),
        std::ptr::null_mut::<rt::c_void>(),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeScheduleBreakImplClosure {
    pub _empty: u8,
}

impl RuntimeScheduleBreakImplClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut v8_isolate::Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut v8_isolate::Isolate, p2: *mut rt::c_void) {
        break_right_now(isolate, EnumSet::<BreakReason, i32> { bits: 128, _of: std::marker::PhantomData });
    }
}

pub unsafe fn add_iterator_internal_properties<IteratorType: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
    isolate: *mut Isolate,
    mut result: DirectHandle<ArrayList>,
    iterator: DirectHandle<IteratorType>,
) -> DirectHandle<ArrayList>
where
    OrderedHashTable<T, N>: NumberOfDeletedElements + HashTableStartIndex + NumberOfElements + NumberOfBuckets,
    T: GetEmpty,
{
    let kind: *const i8 =
        match Map::instance_type(HeapObject::map(iterator.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            instance_types::JS_MAP_KEY_ITERATOR_TYPE => c"keys".as_ptr(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
                c"entries".as_ptr()
            }
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => {
                c"values".as_ptr()
            }
            _ => unreachable!(),
        };
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"[[IteratorHasMore]]".as_ptr(),
            AllocationType::Young,
        )),
        DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            OrderedHashTableIterator::<IteratorType, T>::has_more::<N, M, K>(
                iterator.arrow().arrow().arrow() as *mut OrderedHashTableIterator<IteratorType, T>
            ),
        )),
        AllocationType::Young,
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"[[IteratorIndex]]".as_ptr(),
            AllocationType::Young,
        )),
        direct_handle_tagged::<TaggedObject, Object>(
            JSCollectionIterator::index(iterator.arrow().arrow().arrow() as *const JSCollectionIterator),
            isolate,
        ),
        AllocationType::Young,
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"[[IteratorKind]]".as_ptr(),
            AllocationType::Young,
        )),
        DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            kind,
            AllocationType::Young,
        )),
        AllocationType::Young,
    );
    result
}

impl Runtime {
    pub unsafe fn get_internal_properties(isolate: *mut Isolate, object: DirectHandle<Object>) -> MaybeHandle<JSArray> {
        let mut result = ArrayList::make_isolate(isolate, (8i32 * 2) as u32, AllocationType::Young);
        if is_js_object(object.deref_object()) {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
                        DirectHandle<Object>,
                        DirectHandle<JSObject>,
                        JSObject,
                        Object,
                    >(object)),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            if PrototypeIterator::has_access(iter) {
                PrototypeIterator::advance(iter);
                let mut prototype = DirectHandle::<Object>::from_direct_handle_js_prototype(
                    PrototypeIterator::get_current_with_iterator::<Union<JSReceiver, Null>>(iter),
                );
                if !PrototypeIterator::is_at_end(iter)
                    && PrototypeIterator::has_access(iter)
                    && is_js_global_proxy(object.deref_object())
                {
                    // Skip JSGlobalObject as the [[Prototype]].
                    PrototypeIterator::advance(iter);
                    prototype = DirectHandle::<Object>::from_direct_handle_js_prototype(
                        PrototypeIterator::get_current_with_iterator::<Union<JSReceiver, Null>>(iter),
                    );
                }
                if !is_null_object(prototype.deref_object()) {
                    result = ArrayList::add_object_object(
                        isolate,
                        result,
                        DirectHandle::<Object>::from_handle_string(Factory::new_string_from_static_chars::<14>(
                            Isolate::factory(isolate),
                            rt::literal(b"[[Prototype]]\0"),
                            AllocationType::Young,
                        )),
                        prototype,
                        AllocationType::Young,
                    );
                }
            }
        }
        if is_js_bound_function(object.deref_object()) {
            let function = cast::<DirectHandle<Object>, DirectHandle<JSBoundFunction>, JSBoundFunction, Object>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[TargetFunction]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_js_callable(direct_handle_tagged::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    UnionJSFunctionJSBoundFunction,
                >(
                    JSBoundFunction::bound_target_function(function.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[BoundThis]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_smi_union_3(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberSourceTextModule, TaggedObject>,
                    UnionHeapNumberSourceTextModule,
                >(
                    JSBoundFunction::bound_this(function.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[BoundArgs]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_handle_js_array(Factory::new_js_array_with_elements(
                    Isolate::factory(isolate),
                    DirectHandle::<FixedArrayBase>::from_handle_fixed_array(Factory::copy_fixed_array(
                        Isolate::factory(isolate),
                        handle::<Tagged<FixedArray>, FixedArray>(
                            JSBoundFunction::bound_arguments(function.arrow().arrow().arrow()),
                            isolate,
                        ),
                    )),
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    AllocationType::Young,
                )),
                AllocationType::Young,
            );
        } else if is_js_map_iterator(object.deref_object()) {
            let iterator = cast::<DirectHandle<Object>, DirectHandle<JSMapIterator>, JSMapIterator, Object>(object);
            result = add_iterator_internal_properties::<
                JSMapIterator,
                OrderedHashMap,
                2,
                { OrderedHashMap::PREFIX_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            >(isolate, result, iterator);
        } else if is_js_set_iterator(object.deref_object()) {
            let iterator = cast::<DirectHandle<Object>, DirectHandle<JSSetIterator>, JSSetIterator, Object>(object);
            result = add_iterator_internal_properties::<
                JSSetIterator,
                OrderedHashSet,
                1,
                { OrderedHashSet::PREFIX_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            >(isolate, result, iterator);
        } else if is_js_generator_object(object.deref_object()) {
            let generator =
                cast::<DirectHandle<Object>, DirectHandle<JSGeneratorObject>, JSGeneratorObject, Object>(object);
            let mut status: *const i8 = c"suspended".as_ptr();
            if JSGeneratorObject::is_closed(generator.arrow().arrow().arrow()) {
                status = c"closed".as_ptr();
            } else if JSGeneratorObject::is_executing(generator.arrow().arrow().arrow()) {
                status = c"running".as_ptr();
            }
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[GeneratorState]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    status,
                    AllocationType::Young,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[GeneratorFunction]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_js_function(direct_handle_tagged::<
                    Tagged<JSFunction>,
                    JSFunction,
                >(
                    JSGeneratorObject::function(generator.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[GeneratorReceiver]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    JSGeneratorObject::receiver(generator.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
        } else if is_js_promise(object.deref_object()) {
            let promise = cast::<DirectHandle<Object>, DirectHandle<JSPromise>, JSPromise, Object>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[PromiseState]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    JSPromise::status_with_status(JSPromise::status(promise.arrow().arrow().arrow())),
                    AllocationType::Young,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[PromiseResult]]".as_ptr(),
                    AllocationType::Young,
                )),
                if matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Pending) {
                    DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    ))
                } else {
                    direct_handle_tagged::<TaggedObject, Object>(
                        JSPromise::result(promise.arrow().arrow().arrow()),
                        isolate,
                    )
                },
                AllocationType::Young,
            );
        } else if is_js_proxy(object.deref_object()) {
            let js_proxy = cast::<DirectHandle<Object>, DirectHandle<JSProxy>, JSProxy, Object>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[Handler]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_js_prototype(direct_handle_tagged::<
                    TaggedJSPrototype,
                    Union<JSReceiver, Null>,
                >(
                    JSProxy::handler(js_proxy.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[Target]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_js_prototype(direct_handle_tagged::<
                    TaggedJSPrototype,
                    Union<JSReceiver, Null>,
                >(
                    JSProxy::target(js_proxy.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[IsRevoked]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    JSProxy::is_revoked(js_proxy.arrow().arrow().arrow()),
                )),
                AllocationType::Young,
            );
        } else if is_js_primitive_wrapper(object.deref_object()) {
            let js_value =
                cast::<DirectHandle<Object>, DirectHandle<JSPrimitiveWrapper>, JSPrimitiveWrapper, Object>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[PrimitiveValue]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    JSPrimitiveWrapper::value(js_value.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
        } else if is_js_weak_ref(object.deref_object()) {
            let js_weak_ref = cast::<DirectHandle<Object>, DirectHandle<JSWeakRef>, JSWeakRef, Object>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[WeakRefTarget]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_direct_handle_symbol_union(direct_handle_tagged::<
                    TaggedUnion<UnionJSReceiver>,
                    UnionJSReceiver,
                >(
                    JSWeakRef::target(js_weak_ref.arrow().arrow().arrow()),
                    isolate,
                )),
                AllocationType::Young,
            );
        } else if is_js_deferred_module_namespace(object.deref_object()) {
            let ns = cast::<
                DirectHandle<Object>,
                DirectHandle<JSDeferredModuleNamespace>,
                JSDeferredModuleNamespace,
                Object,
            >(object);
            let mut status: *const i8 = match Module::status(
                JSModuleNamespace::module(ns.arrow().arrow().arrow() as *const JSModuleNamespace).arrow(),
            ) {
                ModuleStatus::Unlinked => c"unlinked".as_ptr(),
                ModuleStatus::PreLinking | ModuleStatus::Linking => c"linking".as_ptr(),
                ModuleStatus::Linked => c"linked".as_ptr(),
                ModuleStatus::Evaluating => c"evaluating".as_ptr(),
                ModuleStatus::EvaluatingAsync => c"evaluating-async".as_ptr(),
                ModuleStatus::Evaluated => c"evaluated".as_ptr(),
                ModuleStatus::EvaluatedError => c"errored".as_ptr(),
            };
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"[[ModuleStatus]]".as_ptr(),
                    AllocationType::Young,
                )),
                DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    status,
                    AllocationType::Young,
                )),
                AllocationType::Young,
            );
        } else if is_js_array_buffer(object.deref_object()) {
            let js_array_buffer =
                cast::<DirectHandle<Object>, DirectHandle<JSArrayBuffer>, JSArrayBuffer, Object>(object);
            if JSArrayBuffer::was_detached(js_array_buffer.arrow().arrow().arrow()) {
                // Mark a detached JSArrayBuffer and such and don't even try to
                // create views for it, since the TypedArray constructors will
                // throw a type_error when the underlying buffer is detached.
                result = ArrayList::add_object_object(
                    isolate,
                    result,
                    DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[IsDetached]]".as_ptr(),
                        AllocationType::Young,
                    )),
                    DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>)),
                    AllocationType::Young,
                );
            } else {
                let byte_length = JSArrayBuffer::byte_length(js_array_buffer.arrow().arrow().arrow());
                const { assert!(JSTypedArray::MAX_BYTE_LENGTH == JSArrayBuffer::MAX_BYTE_LENGTH) };
                {
                    let mut t = rt::room!([TupleExternalArrayType; 4]);
                    *(&raw mut t as *mut TupleExternalArrayType) =
                        TupleExternalArrayType::with_u_external_array_type::<14>(
                            rt::literal(b"[[Int8Array]]\0"),
                            EXTERNAL_INT8_ARRAY,
                            1,
                        );
                    *(&raw mut t as *mut TupleExternalArrayType).add(1) =
                        TupleExternalArrayType::with_u_external_array_type::<15>(
                            rt::literal(b"[[Uint8Array]]\0"),
                            EXTERNAL_UINT8_ARRAY,
                            1,
                        );
                    *(&raw mut t as *mut TupleExternalArrayType).add(2) =
                        TupleExternalArrayType::with_u_external_array_type::<15>(
                            rt::literal(b"[[Int16Array]]\0"),
                            EXTERNAL_INT16_ARRAY,
                            2,
                        );
                    *(&raw mut t as *mut TupleExternalArrayType).add(3) =
                        TupleExternalArrayType::with_u_external_array_type::<15>(
                            rt::literal(b"[[Int32Array]]\0"),
                            EXTERNAL_INT32_ARRAY,
                            4,
                        );
                    let range = initializer_list::<TupleExternalArrayType> {
                        __begin: &raw mut t as *const TupleExternalArrayType,
                        __size: 4,
                    };
                    for at_1 in rt::each(range.begin(), range.end()) {
                        let (name, type_, elem_size) = (*at_1).parts();
                        if rt::rem(byte_length, elem_size) != 0 {
                            continue;
                        }
                        let length: usize = rt::div(byte_length, elem_size);
                        result = ArrayList::add_object_object(
                            isolate,
                            result,
                            DirectHandle::<Object>::from_handle_string(
                                FactoryBase::<Factory>::new_string_from_ascii_checked(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    name,
                                    AllocationType::Young,
                                ),
                            ),
                            DirectHandle::<Object>::from_handle_js_typed_array(Factory::new_js_typed_array(
                                Isolate::factory(isolate),
                                type_,
                                js_array_buffer,
                                0,
                                length,
                                false,
                            )),
                            AllocationType::Young,
                        );
                    }
                }
                result = ArrayList::add_object_object(
                    isolate,
                    result,
                    DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[ArrayBufferByteLength]]".as_ptr(),
                        AllocationType::Young,
                    )),
                    DirectHandle::<Object>::from_direct_handle_number(FactoryBase::<Factory>::new_number_from_size(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        byte_length,
                    )),
                    AllocationType::Young,
                );
                rt::scoped!(
                    shared_ptr<BackingStore>,
                    backing_store = JSArrayBuffer::get_backing_store(js_array_buffer.arrow().arrow().arrow())
                );
                let array_buffer_data: DirectHandle<Object> = if backing_store.to_bool() {
                    DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
                        Isolate,
                        { AllocationType::Young as u8 },
                    >(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BackingStore::id(backing_store.arrow()),
                    ))
                } else {
                    DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>))
                };
                result = ArrayList::add_object_object(
                    isolate,
                    result,
                    DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"[[ArrayBufferData]]".as_ptr(),
                        AllocationType::Young,
                    )),
                    array_buffer_data,
                    AllocationType::Young,
                );
                let memory_symbol =
                    DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<
                        Isolate,
                    >(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ));
                let memory_object = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(js_array_buffer),
                    DirectHandle::<Name>::from_direct_handle_symbol(memory_symbol),
                    StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                ));
                if !is_undefined_object(memory_object.deref_object()) {
                    result = ArrayList::add_object_object(
                        isolate,
                        result,
                        DirectHandle::<Object>::from_handle_string(
                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                c"[[WebAssemblyMemory]]".as_ptr(),
                                AllocationType::Young,
                            ),
                        ),
                        memory_object,
                        AllocationType::Young,
                    );
                }
            }
        } else if is_wasm_instance_object(object.deref_object()) {
            result = add_wasm_instance_object_internal_properties(
                isolate,
                result,
                cast::<DirectHandle<Object>, DirectHandle<WasmInstanceObject>, WasmInstanceObject, Object>(object),
            );
        } else if is_wasm_module_object(object.deref_object()) {
            result = add_wasm_module_object_internal_properties(
                isolate,
                result,
                cast::<DirectHandle<Object>, DirectHandle<WasmModuleObject>, WasmModuleObject, Object>(object),
            );
        } else if is_wasm_table_object(object.deref_object()) {
            result = add_wasm_table_object_internal_properties(
                isolate,
                result,
                cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(object),
            );
        }
        MaybeHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(ArrayList::to_fixed_array(
                isolate,
                result,
                AllocationType::Young,
            )),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        ))
    }
}

pub unsafe fn runtime_get_generator_scope_count(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_generator_scope_count_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_generator_scope_count_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_generator_object(args.index(0)) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // Check arguments.
    let gen_ = args.at::<JSGeneratorObject>(0);
    // Only inspect suspended generator scopes.
    if !JSGeneratorObject::is_suspended(gen_.arrow().arrow()) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // Count the visible scopes.
    let mut n: i32 = 0;
    {
        rt::object!(it = ScopeIterator::construct_with_generator(isolate, gen_));
        while !ScopeIterator::done(it) {
            n = n.wrapping_add(1);
            ScopeIterator::next(it);
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(n).base)
}

pub unsafe fn runtime_get_generator_scope_details(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_generator_scope_details_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_generator_scope_details_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_generator_object(args.index(0)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Check arguments.
    let gen_ = args.at::<JSGeneratorObject>(0);
    let index = number_to_int32(args.index(1));
    // Only inspect suspended generator scopes.
    if !JSGeneratorObject::is_suspended(gen_.arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Find the requested scope.
    let mut n: i32 = 0;
    rt::object!(it = ScopeIterator::construct_with_generator(isolate, gen_));
    while !ScopeIterator::done(it) && n < index {
        n += 1;
        ScopeIterator::next(it);
    }
    if ScopeIterator::done(it) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(ScopeIterator::materialize_scope_details(it).deref().base.base)
}

pub unsafe fn set_scope_variable_value(
    it: *mut ScopeIterator,
    index: i32,
    variable_name: Handle<String>,
    new_value: DirectHandle<Object>,
) -> bool {
    let mut n: i32 = 0;
    while !ScopeIterator::done(it) && n < index {
        n += 1;
        ScopeIterator::next(it);
    }
    if ScopeIterator::done(it) {
        return false;
    }
    ScopeIterator::set_variable_value(it, variable_name, new_value)
}

/// Change variable value in closure or local scope
/// args[0]: number or JsFunction: break id or function
/// args[1]: number: scope index
/// args[2]: string: variable name
/// args[3]: object: new value
///
/// Return true if success and false otherwise
pub unsafe fn runtime_set_generator_scope_variable_value(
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
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_set_generator_scope_variable_value_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_generator_scope_variable_value_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let gen_ = args.at::<JSGeneratorObject>(0);
    let index = number_to_int32(args.index(1));
    let variable_name = args.at::<String>(2);
    let new_value = DirectHandle::<Object>::from_handle(args.at::<Object>(3));
    rt::object!(it = ScopeIterator::construct_with_generator(isolate, gen_));
    let res = set_scope_variable_value(it, index, variable_name, new_value);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(res).base.base.base)
}

pub unsafe fn runtime_get_break_locations(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_break_locations_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_break_locations_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check!(Debug::is_active(Isolate::debug(isolate)), c"isolate->debug()->is_active()");
    let fun = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let shared =
        DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(fun.arrow().arrow().arrow()), isolate);
    // Find the number of break points
    let break_locations = Debug::get_source_break_locations(isolate, shared);
    if is_undefined_object(break_locations.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Return array as JS array
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(cast::<
                DirectHandle<Object>,
                DirectHandle<FixedArray>,
                FixedArray,
                Object,
            >(break_locations)),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

/// Returns the state of break on exceptions
/// args[0]: boolean indicating uncaught exceptions
pub unsafe fn runtime_is_break_on_exception(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Returns the state of break on exceptions
    // args[0]: boolean indicating uncaught exceptions
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_break_on_exception_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_break_on_exception_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let type_arg = number_to_uint32(args.index(0));
    let type_ = ExceptionBreakType::exception_break_type(type_arg);
    let result = Debug::is_break_on_exception(Isolate::debug(isolate), type_);
    TaggedObject::from_tagged_impl(Smi::from_int(result as i32).base)
}

/// Clear all stepping set by prepare_step.
pub unsafe fn runtime_clear_stepping(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Clear all stepping set by prepare_step.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_clear_stepping_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_stepping_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check!(Debug::is_active(Isolate::debug(isolate)), c"isolate->debug()->is_active()");
    Debug::clear_stepping(Isolate::debug(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_get_loaded_script_ids(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_get_loaded_script_ids_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_get_loaded_script_ids_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let instances: DirectHandle<FixedArray> = {
        rt::object!(debug_scope = DebugScope::construct(Isolate::debug(isolate)));
        // Fill the script objects.
        Debug::get_loaded_scripts(Isolate::debug(isolate))
    };
    // Convert the script objects to proper JS objects.
    let instances_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        instances.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    for i in 0..instances_len {
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedObject, Tagged<Script>, Script, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                instances.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
            isolate,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            instances.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            Smi::from_int(Script::id(script.arrow().arrow().arrow())),
        );
    }
    // Return result as a JS array.
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(instances),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_function_get_inferred_name(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_get_inferred_name_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_inferred_name_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let f = args.index(0);
    if is_js_function(f) {
        return TaggedObject::from_tagged_impl(
            SharedFunctionInfo::inferred_name(
                JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(f).arrow()).arrow(),
            )
            .base
            .base,
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base)
}

/// Performs a GC.
/// Presently, it only does a full GC.
pub unsafe fn runtime_collect_garbage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Performs a GC.
    // Presently, it only does a full GC.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_collect_garbage_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_collect_garbage_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    Heap::precise_collect_all_garbage(
        Isolate::heap(isolate),
        <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
        GarbageCollectionReason::Runtime,
        NO_GC_CALLBACK_FLAGS,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn script_line_position(isolate: *mut Isolate, script: DirectHandle<Script>, int_line: i32) -> i32 {
    if int_line < 0 {
        return -1;
    }
    let line = int_line as u32;
    if matches!(Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
        // Wasm positions are relative to the start of the module.
        return 0;
    }
    Script::init_line_ends(isolate, script);
    let line_ends_array = cast::<TaggedSmiUnionFixedArray, Tagged<FixedArray>, FixedArray, Union<Smi, FixedArray>>(
        Script::line_ends(script.arrow().arrow().arrow()),
    );
    let line_count = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        line_ends_array.arrow() as *const FixedArrayBase,
    ));
    if line == 0 {
        return 0;
    }
    // If line == line_count, we return the first position beyond the last line.
    if line > line_count {
        return -1;
    }
    Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
        line_ends_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
        line - 1,
    ))
    .wrapping_add(1)
}

pub unsafe fn script_line_position_with_offset(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
    line: i32,
    offset: i32,
) -> i32 {
    if line < 0 || offset < 0 {
        return -1;
    }
    if line == 0 || offset == 0 {
        return script_line_position(isolate, script, line).wrapping_add(offset);
    }
    let mut info = ScriptPositionInfo::new();
    if !Script::get_position_info_script(script, offset, &raw mut info, OffsetFlag::NoOffset) {
        return -1;
    }
    let total_line = info.line.wrapping_add(line);
    script_line_position(isolate, script, total_line)
}

pub unsafe fn get_js_position_info(
    script: DirectHandle<Script>,
    position: i32,
    offset_flag: OffsetFlag,
    isolate: *mut Isolate,
) -> DirectHandle<Object> {
    let mut info = ScriptPositionInfo::new();
    if !Script::get_position_info_script(script, position, &raw mut info, offset_flag) {
        return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    let is_wasm_script = matches!(Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm);
    let source_text = DirectHandle::<String>::from_handle(if is_wasm_script {
        Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>))
    } else {
        Factory::new_sub_string_handle(
            Isolate::factory(isolate),
            handle::<Tagged<String>, String>(
                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                    script.arrow().arrow().arrow(),
                )),
                isolate,
            ),
            info.line_start as u32,
            info.line_end as u32,
        )
    });
    let jsinfo = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::script_string_2::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_script(script),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::position_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(position),
            isolate,
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::line_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(info.line),
            isolate,
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::column_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(info.column),
            isolate,
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::source_text_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle(source_text),
        NONE,
    );
    DirectHandle::from_direct_handle_js_object(jsinfo)
}

pub unsafe fn script_location_from_line(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
    opt_line: DirectHandle<Object>,
    opt_column: DirectHandle<Object>,
    offset: i32,
) -> DirectHandle<Object> {
    // Line and column are possibly undefined and we need to handle these cases,
    // additionally subtracting corresponding offsets.

    let mut line: i32 = 0;
    if !is_null_or_undefined(opt_line.deref_object()) {
        check!(is_number(opt_line.deref_object()), c"IsNumber(*opt_line)");
        line =
            number_to_int32(opt_line.deref_object()).wrapping_sub(Script::line_offset(script.arrow().arrow().arrow()));
    }
    let mut column: i32 = 0;
    if !is_null_or_undefined(opt_column.deref_object()) {
        check!(is_number(opt_column.deref_object()), c"IsNumber(*opt_column)");
        column = number_to_int32(opt_column.deref_object());
        if line == 0 {
            column = column.wrapping_sub(Script::column_offset(script.arrow().arrow().arrow()));
        }
    }
    let line_position = script_line_position_with_offset(isolate, script, line, offset);
    if line_position < 0 || column < 0 {
        return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    get_js_position_info(script, line_position.wrapping_add(column), OffsetFlag::NoOffset, isolate)
}

/// Slow traversal over all scripts on the heap.
pub unsafe fn get_script_by_id(isolate: *mut Isolate, needle: i32, result: *mut DirectHandle<Script>) -> bool {
    rt::local!(iterator = ScriptIterator::construct(isolate));
    let mut script = ScriptIterator::next(iterator);
    while !script.base.is_null() {
        if Script::id(script.arrow()) == needle {
            *result = direct_handle_tagged::<Tagged<Script>, Script>(script, isolate);
            return true;
        }
        script = ScriptIterator::next(iterator);
    }
    false
}

/// TODO(5530): Rename once conflicting function has been deleted.
pub unsafe fn runtime_script_location_from_line2(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(5530): Rename once conflicting function has been deleted.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_script_location_from_line2_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_script_location_from_line2_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scriptid = number_to_int32(args.index(0));
    let opt_line = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let opt_column = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let offset = number_to_int32(args.index(3));
    let mut script = DirectHandle::<Script>::new();
    check!(get_script_by_id(isolate, scriptid, &raw mut script), c"GetScriptById(isolate, scriptid, &script)");
    script_location_from_line(isolate, script, opt_line, opt_column, offset).deref_object()
}

/// On function call, depending on circumstances, prepare for stepping in,
/// or perform a side effect check.
pub unsafe fn runtime_debug_on_function_call(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // On function call, depending on circumstances, prepare for stepping in,
    // or perform a side effect check.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_on_function_call_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_on_function_call_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let fun = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let receiver = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    if Debug::needs_check_on_function_call(Isolate::debug(isolate)) {
        // Ensure that the callee will perform debug check on function call too.
        let shared =
            DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(fun.arrow().arrow().arrow()), isolate);
        Debug::deoptimize_function(Isolate::debug(isolate), shared);
        if matches!(Isolate::debug_execution_mode(isolate), ExecutionMode::SideEffects) {
            // Side-effect free evaluation always runs with breaks disabled, so
            // there is no need to prepare stepping, even if stepping or a pause on
            // the next function call was requested before the evaluation started.
            if !Debug::perform_side_effect_check(Isolate::debug(isolate), fun, receiver) {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
        } else if Debug::last_step_action(Isolate::debug(isolate)) as i32 >= StepAction::StepInto as i32
            || Debug::step_over_enters_functions(Isolate::debug(isolate))
            || Debug::break_on_next_function_call(Isolate::debug(isolate))
        {
            Debug::prepare_step_in(Isolate::debug(isolate), fun);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Set one shot breakpoints for the suspended generator object.
pub unsafe fn runtime_debug_prepare_step_in_suspended_generator(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Set one shot breakpoints for the suspended generator object.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_prepare_step_in_suspended_generator_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_prepare_step_in_suspended_generator_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Debug::prepare_step_in_suspended_generator(Isolate::debug(isolate));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn make_range_object(isolate: *mut Isolate, range: *const CoverageBlock) -> DirectHandle<JSObject> {
    let factory = Isolate::factory(isolate);
    let start_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"start".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ));
    let end_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"end".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ));
    let count_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"count".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ));
    let range_obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
    JSObject::add_property(
        isolate,
        range_obj,
        DirectHandle::<Name>::from_direct_handle(start_string),
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            (*range).start,
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        range_obj,
        DirectHandle::<Name>::from_direct_handle(end_string),
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            (*range).end,
        )),
        NONE,
    );
    JSObject::add_property(
        isolate,
        range_obj,
        DirectHandle::<Name>::from_direct_handle(count_string),
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, (*range).count)),
        NONE,
    );
    range_obj
}

pub unsafe fn runtime_debug_collect_coverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_collect_coverage_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_collect_coverage_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Collect coverage data.
    rt::scoped!(UniquePtrCoverage, coverage = UniquePtrCoverage::new());
    if Isolate::is_best_effort_code_coverage(isolate) {
        UniquePtrCoverage::assign_move_unique_ptr_move(
            &raw mut coverage,
            &mut rt::scoped(Coverage::collect_best_effort(isolate)).0,
        );
    } else {
        UniquePtrCoverage::assign_move_unique_ptr_move(
            &raw mut coverage,
            &mut rt::scoped(Coverage::collect_precise(isolate)).0,
        );
    }
    let factory = Isolate::factory(isolate);
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = VectorCoverageScript::size(coverage.arrow() as *const VectorCoverageScript) as i32;
    // Prepare property keys.
    let scripts_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        num_scripts as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let script_string = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::script_string_2::<Isolate>(factory as *mut FactoryBase<Factory>),
    );
    for i in 0..num_scripts {
        let script_data = VectorCoverageScript::at(coverage.arrow() as *mut VectorCoverageScript, i as usize)
            as *const CoverageScript;
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorCoverageBlock, ranges = VectorCoverageBlock::new());
        let num_functions = VectorCoverageFunction::size(&raw const (*script_data).functions) as i32;
        for j in 0..num_functions {
            let function_data = VectorCoverageFunction::index_const(&raw const (*script_data).functions, j as usize);
            VectorCoverageBlock::emplace_back_21::<i32, i32, u32>(
                &raw mut ranges,
                (*function_data).start,
                (*function_data).end,
                (*function_data).count,
            );
            let mut k: usize = 0;
            while k < VectorCoverageBlock::size(&raw const (*function_data).blocks) {
                let block_data = VectorCoverageBlock::index_const(&raw const (*function_data).blocks, k);
                VectorCoverageBlock::emplace_back_21::<i32, i32, u32>(
                    &raw mut ranges,
                    (*block_data).start,
                    (*block_data).end,
                    (*block_data).count,
                );
                k += 1;
            }
        }
        let num_ranges = VectorCoverageBlock::size(&raw const ranges) as i32;
        let ranges_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            num_ranges as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for j in 0..num_ranges {
            let range_object = make_range_object(isolate, VectorCoverageBlock::index(&raw mut ranges, j as usize));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                ranges_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                j as u32,
                TaggedObject::from_tagged_impl(range_object.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let script_obj = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(ranges_array),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        ));
        JSObject::add_property(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(script_obj),
            DirectHandle::<Name>::from_direct_handle(script_string),
            DirectHandle::<Object>::from_direct_handle_string(direct_handle_tagged::<
                TaggedStringUnion,
                Union<String, Undefined>,
            >(
                Script::source((*script_data).script.arrow().arrow()),
                isolate,
            )),
            NONE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            scripts_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            TaggedObject::from_tagged_impl(script_obj.deref().base.base),
            DEFAULT_MODE,
        );
    }
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(scripts_array),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_debug_collect_wasm_coverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_collect_wasm_coverage_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_collect_wasm_coverage_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Collect Wasm coverage data.
    rt::scoped!(UniquePtrCoverage, coverage = Coverage::collect_wasm_data(isolate));
    let factory = Isolate::factory(isolate);
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = VectorCoverageScript::size(coverage.arrow() as *const VectorCoverageScript) as i32;
    let scripts_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        num_scripts as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..num_scripts {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let script_data = VectorCoverageScript::at(coverage.arrow() as *mut VectorCoverageScript, i as usize)
            as *const CoverageScript;
        let script = (*script_data).script;
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = Script::wasm_native_module(script.arrow().arrow()));
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
        rt::scoped!(VectorCoverageBlock, ranges = VectorCoverageBlock::new());
        let num_functions = VectorCoverageFunction::size(&raw const (*script_data).functions) as i32;
        let code_start = if num_functions > 0 {
            (*VectorWasmFunction::index_const(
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
                (*VectorWasmFunction::index_const(&raw const (*module).functions, function_index as usize))
                    .code
                    .offset();
            let function_data = VectorCoverageFunction::index_const(&raw const (*script_data).functions, j as usize);
            let mut k: usize = 0;
            while k < VectorCoverageBlock::size(&raw const (*function_data).blocks) {
                let block_data = VectorCoverageBlock::index_const(&raw const (*function_data).blocks, k);
                VectorCoverageBlock::emplace_back_22::<u32, u32, u32, u32, u32, *const u32>(
                    &raw mut ranges,
                    function_start_offset.wrapping_sub(code_start as u32).wrapping_add((*block_data).start as u32),
                    function_start_offset.wrapping_sub(code_start as u32).wrapping_add((*block_data).end as u32),
                    (*block_data).count,
                );
                k += 1;
            }
        }
        let num_ranges = VectorCoverageBlock::size(&raw const ranges) as i32;
        let ranges_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            num_ranges as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for j in 0..num_ranges {
            let range_object = make_range_object(isolate, VectorCoverageBlock::index(&raw mut ranges, j as usize));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                ranges_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                j as u32,
                TaggedObject::from_tagged_impl(range_object.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let ranges_obj = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(ranges_array),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            scripts_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            TaggedObject::from_tagged_impl(ranges_obj.deref().base.base),
            DEFAULT_MODE,
        );
    }
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(scripts_array),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_debug_toggle_precise_coverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_toggle_precise_coverage_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_toggle_precise_coverage_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let enable =
        Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(0)).arrow(), isolate);
    Coverage::select_mode(isolate, if enable { CoverageMode::PreciseCount } else { CoverageMode::BestEffort });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_toggle_block_coverage(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_toggle_block_coverage_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_toggle_block_coverage_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let enable =
        Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(0)).arrow(), isolate);
    Coverage::select_mode(isolate, if enable { CoverageMode::BlockCount } else { CoverageMode::BestEffort });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_inc_block_counter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_inc_block_counter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_inc_block_counter_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Never called. See the inc_block_counter builtin instead.
    unreachable!()
}

pub unsafe fn runtime_debug_async_function_suspended(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_async_function_suspended_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_async_function_suspended_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSPromise>::from_handle(args.at::<JSPromise>(0));
    let outer_promise = DirectHandle::<JSPromise>::from_handle(args.at::<JSPromise>(1));
    let reject_handler = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(2));
    let generator = DirectHandle::<JSGeneratorObject>::from_handle(args.at::<JSGeneratorObject>(3));
    // Allocate the throwaway promise and fire the appropriate init
    // hook for the throwaway promise (passing the {promise} as its
    // parent).
    let throwaway =
        DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise_without_hook(Isolate::factory(isolate)));
    let skip_frame_count: i32 = 1;
    Isolate::on_async_function_suspended(isolate, throwaway, promise, skip_frame_count);
    // The Promise will be thrown away and not handled, but it
    // shouldn't trigger unhandled reject events as its work is done
    JSPromise::set_has_handler(throwaway.arrow().arrow().arrow(), true);
    // Enable proper debug support for promises.
    if Debug::is_active(Isolate::debug(isolate)) {
        Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function(reject_handler),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::promise_forwarding_handler_symbol::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .check();
        // Mark the dependency to {outer_promise} in case the {throwaway}
        // Promise is found on the Promise stack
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
        let awaited_by_holder =
            DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
            ));
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
            awaited_by_holder.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            0,
            TaggedMaybeObject::from_tagged_weak::<JSGeneratorObject>(make_weak::<JSGeneratorObject>(generator.deref())),
            DEFAULT_MODE,
        );
        Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_promise(promise),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::promise_awaited_by_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_weak_fixed_array(awaited_by_holder),
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .check();
    }
    TaggedObject::from_tagged_impl(throwaway.deref().base.base)
}

pub unsafe fn runtime_debug_promise_then(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_debug_promise_then_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_promise_then_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(0));
    if is_js_promise_heap_object(promise.deref().base) {
        Isolate::on_promise_then(
            isolate,
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSPromise>, JSPromise, JSReceiver>(promise),
        );
    }
    TaggedObject::from_tagged_impl(promise.deref().base.base)
}

pub unsafe fn runtime_profile_create_snapshot_data_blob(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_profile_create_snapshot_data_blob_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_profile_create_snapshot_data_blob_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Used only by the test/memory/Memory.json benchmark. This creates a snapshot
    // blob and outputs various statistics around it.

    disable_embedded_blob_refcounting();
    // We use this flag to tell the serializer not to finalize/seal RO space -
    // this already happened after deserializing the main Isolate.
    let blob =
        create_snapshot_data_blob_internal(FunctionCodeHandling::Clear, *NO_EMBEDDED_SOURCE.p(), SERIALIZER_FLAGS);
    if !(blob.data as *mut i8).is_null() {
        rt::operator_delete(blob.data as *mut rt::c_void);
    }
    // Track the embedded blob size as well.
    let d = EmbeddedData::from_blob_with_isolate(isolate);
    print_f(
        c"Embedded blob is %d bytes\n".as_ptr(),
        rt::va!(EmbeddedData::code_size(&raw const d).wrapping_add(EmbeddedData::data_size(&raw const d)) as i32),
    );
    free_current_embedded_blob();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub static NO_EMBEDDED_SOURCE: rt::Const<*mut i8> = rt::Const::new(std::ptr::null_mut::<i8>());

/// We use this flag to tell the serializer not to finalize/seal RO space -
/// this already happened after deserializing the main Isolate.
pub const SERIALIZER_FLAGS: FlagsFooEnum =
    FlagsFooEnum { mask: Snapshot::ALLOW_ACTIVE_ISOLATE_FOR_TESTING, _of: std::marker::PhantomData };
