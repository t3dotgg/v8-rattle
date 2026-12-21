// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-debug.cc

use std::marker::PhantomData;
use crate::instance_types;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_maybe::just;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_snapshot::FunctionCodeHandling;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::vector::vector;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::flags::{Flags, GCFlags};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::vector_of_2;
use crate::src::builtins::builtins_collections_gen::HashTableStartIndex;
use crate::src::builtins::builtins_iterator::iterable_for_each_allow_js_execution;
use crate::src::common::globals::{
    AllocationHint, AllocationType, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT8_ARRAY, ExternalArrayType, GarbageCollectionReason, NewJSObjectType, ShouldThrow, StoreOrigin,
    WhereToStart,
};
use crate::src::debug::debug::{Debug, DebugScope, ExceptionBreakType, IgnoreBreakMode, ReturnValueScope, StepAction};
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock};
use crate::src::debug::debug_interface::break_right_now;
use crate::src::debug::debug_scopes::ScopeIterator;
use crate::src::debug::debug_wasm_objects::{
    add_wasm_instance_object_internal_properties, add_wasm_module_object_internal_properties,
    add_wasm_table_object_internal_properties,
};
use crate::src::debug::interface_types::CoverageMode;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{InterpretedFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::{Isolate, disable_embedded_blob_refcounting, free_current_embedded_blob};
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::heap::GCFlag;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::conversions::{number_to_int32, number_to_uint32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::cast;
use crate::src::objects::debug_objects::ExecutionMode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, WeakFixedArray};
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
use crate::src::objects::module::{JSDeferredModuleNamespace, ModuleStatus};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::oddball_predicates::{
    is_exception_hole_object, is_null_object, is_null_or_undefined, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::{
    GetEmpty, KeyAt, NumberOfDeletedElements, NumberOfElements, OrderedHashMap, OrderedHashSet, OrderedHashTable,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion, make_weak};
use crate::src::objects::union::{JSPrototype, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::runtime::runtime_utils::{ObjectPair, make_pair};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::snapshot::{Snapshot, create_snapshot_data_blob_internal};
use crate::src::utils::utils::printf;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTableObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::execution::frames::StackFrame, src::objects::heap_object::is_context_heap_object,
    src::objects::heap_object::is_js_global_object,
};

pub unsafe fn runtime_iterable_for_each(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_iterable_for_each_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_iterable_for_each_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let iterable = args.at::<Object, Handle<Object>>(0);
    let callback = args.at::<JSReceiver, Handle_2<JSReceiver>>(1);
    let int_visitor = move |val: i32| -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let mut argv: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_from_int(val))];
        !Execution::call(
            isolate,
            DirectHandle::from_handle_js_receiver(callback),
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
            vector_of_2(argv.p()).to_vector(),
        )
        .is_null()
    };
    let double_visitor = move |val: f64| -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let mut argv: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(val))];
        !Execution::call(
            isolate,
            DirectHandle::from_handle_js_receiver(callback),
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
            vector_of_2(argv.p()).to_vector(),
        )
        .is_null()
    };
    let generic_visitor = move |val: DirectHandle<Object, Handle<Object>>| -> bool {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let mut argv: [DirectHandle<Object, Handle<Object>>; 1] = [val];
        !Execution::call(
            isolate,
            DirectHandle::from_handle_js_receiver(callback),
            DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
            vector_of_2(argv.p()).to_vector(),
        )
        .is_null()
    };
    if iterable_for_each_allow_js_execution(
        isolate,
        DirectHandle::from_handle(iterable),
        int_visitor,
        double_visitor,
        generic_visitor,
        Ptr::null(),
        optional_2::from_nullopt_t(NULLOPT),
    )
    .is_null()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_break_on_bytecode(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> ObjectPair {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_break_on_bytecode_impl(args, isolate)
}

#[inline(always)]
pub unsafe fn runtime_debug_break_on_bytecode_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> ObjectPair {
    // DCHECK_EQ(1, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Return value can be changed by debugger. Last set value will be used as
    // return value.
    rt::object!(result_scope = ReturnValueScope::construct(isolate.debug()));
    isolate.debug().set_return_value(value.deref_object());
    // Get the top-most JavaScript frame.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    if matches!(isolate.debug_execution_mode(), ExecutionMode::Breakpoints) {
        isolate.debug().break_(it.frame(), direct_handle_tagged(it.frame().function(), isolate));
    }
    // If the user requested to restart a frame, there is no need
    // to get the return value or check the bytecode for side-effects.
    if isolate.debug().is_restart_frame_scheduled() {
        let exception = isolate.terminate_execution();
        return make_pair(exception, TaggedObject::from_tagged_impl(Smi::from_int(Bytecode::Illegal as i32).base));
    }
    // Return the handler from the original bytecode array.
    rt::dcheck!(StackFrame::is_interpreted(&*it.frame()));
    let interpreted_frame = it.frame().cast::<InterpretedFrame>();
    if matches!(isolate.debug_execution_mode(), ExecutionMode::SideEffects) {
        let side_effect_check_failed = !isolate.debug().perform_side_effect_check_at_bytecode(interpreted_frame);
        if side_effect_check_failed {
            return make_pair(
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base),
                TaggedObject::from_tagged_impl(Smi::from_int(Bytecode::Illegal as i32).base),
            );
        }
    }
    let interrupt_object = isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
    if is_exception_hole_object(interrupt_object) {
        return make_pair(
            interrupt_object,
            TaggedObject::from_tagged_impl(Smi::from_int(Bytecode::Illegal as i32).base),
        );
    }
    // Make sure to only access these objects after the side effect check and
    // interrupt handling, as both can allocate or modify debugger state.
    let bytecode_array = interpreted_frame.get_original_bytecode_array();
    let bytecode_offset = interpreted_frame.get_bytecode_offset();
    let bytecode = Bytecodes::from_byte(bytecode_array.get(bytecode_offset));
    if Bytecodes::returns(bytecode) {
        // If we are returning (or suspending), reset the bytecode array on the
        // interpreted stack frame to the non-debug variant so that the interpreter
        // entry trampoline sees the return/suspend bytecode rather than the
        // DebugBreak.
        interpreted_frame.patch_bytecode_array(bytecode_array);
    }
    make_pair(isolate.debug().return_value(), TaggedObject::from_tagged_impl(Smi::from_int(bytecode as i32).base))
}

pub unsafe fn runtime_debug_break_at_entry(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_break_at_entry_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_break_at_entry_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    // DCHECK(function->shared()->break_at_entry(isolate));
    // Get the top-most JavaScript frame. This is the debug target function.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    // DCHECK_EQ(*function, it.frame()->function());
    // Check whether the next JS frame is closer than the last API entry.
    // if yes, then the call to the debug target came from JavaScript. Otherwise,
    // the call to the debug target came from API. Do not break for the latter.
    it.advance();
    if !it.done() && it.frame().fp() < isolate.thread_local_top_mut().last_api_entry {
        isolate.debug().break_(it.frame(), function);
        if isolate.debug().is_restart_frame_scheduled() {
            return isolate.terminate_execution();
        }
    }
    TaggedObject::from_tagged_impl(function.shared().get_code(isolate).base.base)
}

pub unsafe fn runtime_handle_debugger_statement(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_handle_debugger_statement_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_handle_debugger_statement_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    if isolate.debug().break_points_active() {
        isolate.debug().handle_debug_break(
            IgnoreBreakMode::IgnoreIfTopFrameBlackboxed,
            BreakReasons { bits: 32, _of: PhantomData },
        );
        if isolate.debug().is_restart_frame_scheduled() {
            return isolate.terminate_execution();
        }
    }
    isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect)
}

pub unsafe fn runtime_schedule_break(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_schedule_break_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_schedule_break_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    isolate.request_interrupt(
        Some(|isolate: *mut v8_isolate::Isolate, _: *mut rt::c_void| {
            let isolate = Ptr::new(isolate);
            break_right_now(isolate, BreakReasons { bits: 128, _of: PhantomData });
        }),
        Ptr::null(),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn add_iterator_internal_properties<IteratorType: Copy, T: Copy, const N: i32, const M: i32>(
    isolate: Ptr<Isolate>,
    mut result: DirectHandle<ArrayList>,
    iterator: DirectHandle<IteratorType>,
) -> DirectHandle<ArrayList>
where
    OrderedHashTable<T, N>: NumberOfDeletedElements + HashTableStartIndex + NumberOfElements + KeyAt,
    T: GetEmpty,
{
    let kind: Ptr<i8> = match iterator.arrow().arrow().arrow().cast::<HeapObject>().map().instance_type() {
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => c"keys".p(),
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
            c"entries".p()
        }
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => c"values".p(),
        _ => unreachable!(),
    };
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_handle_string(
            isolate.factory().new_string_from_ascii_checked(c"[[IteratorHasMore]]".p(), AllocationType::Young),
        ),
        DirectHandle::<Object, Handle<Object>>::from_handle_boolean(isolate.factory().to_boolean(
            iterator.arrow().arrow().arrow().cast::<OrderedHashTableIterator<IteratorType, T>>().has_more::<N, M>(),
        )),
        AllocationType::Young,
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_handle_string(
            isolate.factory().new_string_from_ascii_checked(c"[[IteratorIndex]]".p(), AllocationType::Young),
        ),
        direct_handle_tagged(iterator.arrow().arrow().arrow().cast::<JSCollectionIterator>().index(), isolate),
        AllocationType::Young,
    );
    result = ArrayList::add_object_object(
        isolate,
        result,
        DirectHandle::from_handle_string(
            isolate.factory().new_string_from_ascii_checked(c"[[IteratorKind]]".p(), AllocationType::Young),
        ),
        DirectHandle::from_handle_string(isolate.factory().new_string_from_ascii_checked(kind, AllocationType::Young)),
        AllocationType::Young,
    );
    result
}

impl Runtime {
    pub unsafe fn get_internal_properties(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<JSArray> {
        let mut result = ArrayList::make_isolate(isolate, (8i32 * 2) as u32, AllocationType::Young);
        if is_js_object(object.deref_object()) {
            rt::local!(
                iter = PrototypeIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(object)),
                    WhereToStart::StartAtReceiver,
                    WhereToEnd::END_AT_NULL
                )
            );
            if iter.has_access() {
                iter.advance();
                let mut prototype = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_prototype(
                    PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter),
                );
                if !iter.is_at_end() && iter.has_access() && is_js_global_proxy(object.deref_object()) {
                    // Skip JSGlobalObject as the [[Prototype]].
                    rt::dcheck!(is_js_global_object(prototype.deref_object()));
                    iter.advance();
                    prototype = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_prototype(
                        PrototypeIterator::get_current_with_iterator::<JSPrototype, Handle<JSPrototype>>(iter),
                    );
                }
                if !is_null_object(prototype.deref_object()) {
                    result = ArrayList::add_object_object(
                        isolate,
                        result,
                        DirectHandle::from_handle_string(isolate.factory().new_string_from_static_chars::<14>(
                            Ptr::new(rt::literal(b"[[Prototype]]\0")),
                            AllocationType::Young,
                        )),
                        prototype,
                        AllocationType::Young,
                    );
                }
            }
        }
        if is_js_bound_function(object.deref_object()) {
            let function = cast::<JSBoundFunction, Object, _, DirectHandle<JSBoundFunction>>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[TargetFunction]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_direct_handle_js_callable(direct_handle_tagged(
                    function.bound_target_function(),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[BoundThis]]".p(), AllocationType::Young),
                ),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union_3(direct_handle_tagged(
                    function.bound_this(),
                    isolate,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[BoundArgs]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_handle_js_array(isolate.factory().new_js_array_with_elements(
                    DirectHandle::from_handle_fixed_array(
                        isolate.factory().copy_fixed_array(handle(function.bound_arguments(), isolate)),
                    ),
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    AllocationType::Young,
                )),
                AllocationType::Young,
            );
        } else if is_js_map_iterator(object.deref_object()) {
            let iterator = cast::<JSMapIterator, Object, _, DirectHandle<JSMapIterator>>(object);
            result = add_iterator_internal_properties::<_, OrderedHashMap, 2, { OrderedHashMap::PREFIX_SIZE }>(
                isolate, result, iterator,
            );
        } else if is_js_set_iterator(object.deref_object()) {
            let iterator = cast::<JSSetIterator, Object, _, DirectHandle<JSSetIterator>>(object);
            result = add_iterator_internal_properties::<_, OrderedHashSet, 1, { OrderedHashSet::PREFIX_SIZE }>(
                isolate, result, iterator,
            );
        } else if is_js_generator_object(object.deref_object()) {
            let generator = cast::<JSGeneratorObject, Object, _, DirectHandle<JSGeneratorObject>>(object);
            let mut status = c"suspended".p();
            if generator.is_closed() {
                status = c"closed".p();
            } else if generator.is_executing() {
                status = c"running".p();
                // DCHECK(generator->is_suspended());
            }
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[GeneratorState]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(status, AllocationType::Young),
                ),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"[[GeneratorFunction]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_direct_handle_js_function(direct_handle_tagged(generator.function(), isolate)),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"[[GeneratorReceiver]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_direct_handle_js_any(direct_handle_tagged(generator.receiver(), isolate)),
                AllocationType::Young,
            );
        } else if is_js_promise(object.deref_object()) {
            let promise = cast::<JSPromise, Object, _, DirectHandle<JSPromise>>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[PromiseState]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_handle_string(isolate.factory().new_string_from_ascii_checked(
                    JSPromise::status_with_status(promise.status()),
                    AllocationType::Young,
                )),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[PromiseResult]]".p(), AllocationType::Young),
                ),
                if matches!(promise.status(), PromiseState::Pending) {
                    DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value())
                } else {
                    direct_handle_tagged::<Object, _, Handle<Object>>(promise.result(), isolate)
                },
                AllocationType::Young,
            );
        } else if is_js_proxy(object.deref_object()) {
            let js_proxy = cast::<JSProxy, Object, _, DirectHandle<JSProxy>>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[Handler]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_direct_handle_js_prototype(direct_handle_tagged(js_proxy.handler(), isolate)),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[Target]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_direct_handle_js_prototype(direct_handle_tagged(js_proxy.target(), isolate)),
                AllocationType::Young,
            );
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[IsRevoked]]".p(), AllocationType::Young),
                ),
                DirectHandle::<Object, Handle<Object>>::from_handle_boolean(
                    isolate.factory().to_boolean(js_proxy.is_revoked()),
                ),
                AllocationType::Young,
            );
        } else if is_js_primitive_wrapper(object.deref_object()) {
            let js_value = cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[PrimitiveValue]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_direct_handle_js_any(direct_handle_tagged(js_value.value(), isolate)),
                AllocationType::Young,
            );
        } else if is_js_weak_ref(object.deref_object()) {
            let js_weak_ref = cast::<JSWeakRef, Object, _, DirectHandle<JSWeakRef>>(object);
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[WeakRefTarget]]".p(), AllocationType::Young),
                ),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_symbol_union(direct_handle_tagged(
                    js_weak_ref.target(),
                    isolate,
                )),
                AllocationType::Young,
            );
        } else if is_js_deferred_module_namespace(object.deref_object()) {
            let ns = cast::<JSDeferredModuleNamespace, Object, _, DirectHandle<JSDeferredModuleNamespace>>(object);
            let mut status: Ptr<i8> = match ns.module().status() {
                ModuleStatus::Unlinked => c"unlinked".p(),
                ModuleStatus::PreLinking | ModuleStatus::Linking => c"linking".p(),
                ModuleStatus::Linked => c"linked".p(),
                ModuleStatus::Evaluating => c"evaluating".p(),
                ModuleStatus::EvaluatingAsync => c"evaluating-async".p(),
                ModuleStatus::Evaluated => c"evaluated".p(),
                ModuleStatus::EvaluatedError => c"errored".p(),
            };
            result = ArrayList::add_object_object(
                isolate,
                result,
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(c"[[ModuleStatus]]".p(), AllocationType::Young),
                ),
                DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(status, AllocationType::Young),
                ),
                AllocationType::Young,
            );
        } else if is_js_array_buffer(object.deref_object()) {
            let js_array_buffer = cast::<JSArrayBuffer, Object, _, DirectHandle<JSArrayBuffer>>(object);
            if js_array_buffer.was_detached() {
                // Mark a detached JSArrayBuffer and such and don't even try to
                // create views for it, since the TypedArray constructors will
                // throw a type_error when the underlying buffer is detached.
                result = ArrayList::add_object_object(
                    isolate,
                    result,
                    DirectHandle::from_handle_string(
                        isolate.factory().new_string_from_ascii_checked(c"[[IsDetached]]".p(), AllocationType::Young),
                    ),
                    DirectHandle::from_handle_true(isolate.factory().true_value()),
                    AllocationType::Young,
                );
            } else {
                let byte_length = js_array_buffer.byte_length();
                const { assert!(JSTypedArray::MAX_BYTE_LENGTH == JSArrayBuffer::MAX_BYTE_LENGTH) };
                {
                    let mut t = rt::room!([tuple<Ptr<i8>, ExternalArrayType, usize>; 4]);
                    *t.p().cast::<tuple<Ptr<i8>, ExternalArrayType, usize>>().m() =
                        tuple::with_3_values_0_external_array_type::<14>(
                            Ptr::new(rt::literal(b"[[Int8Array]]\0")),
                            EXTERNAL_INT8_ARRAY,
                            1,
                        );
                    *t.p().cast::<tuple<Ptr<i8>, ExternalArrayType, usize>>().add(1).m() =
                        tuple::with_3_values_0_external_array_type::<15>(
                            Ptr::new(rt::literal(b"[[Uint8Array]]\0")),
                            EXTERNAL_UINT8_ARRAY,
                            1,
                        );
                    *t.p().cast::<tuple<Ptr<i8>, ExternalArrayType, usize>>().add(2).m() =
                        tuple::with_3_values_0_external_array_type::<15>(
                            Ptr::new(rt::literal(b"[[Int16Array]]\0")),
                            EXTERNAL_INT16_ARRAY,
                            2,
                        );
                    *t.p().cast::<tuple<Ptr<i8>, ExternalArrayType, usize>>().add(3).m() =
                        tuple::with_3_values_0_external_array_type::<15>(
                            Ptr::new(rt::literal(b"[[Int32Array]]\0")),
                            EXTERNAL_INT32_ARRAY,
                            4,
                        );
                    let range = initializer_list::<tuple<Ptr<i8>, ExternalArrayType, usize>>::of(t.p().raw());
                    for at_1 in rt::each(range.begin(), range.end()) {
                        let (name, type_, elem_size) = at_1.parts();
                        if rt::rem(byte_length, elem_size) != 0 {
                            continue;
                        }
                        let length: usize = rt::div(byte_length, elem_size);
                        result = ArrayList::add_object_object(
                            isolate,
                            result,
                            DirectHandle::from_handle_string(
                                isolate.factory().new_string_from_ascii_checked(name, AllocationType::Young),
                            ),
                            DirectHandle::from_handle_js_typed_array(isolate.factory().new_js_typed_array(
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
                    DirectHandle::from_handle_string(
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"[[ArrayBufferByteLength]]".p(), AllocationType::Young),
                    ),
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(
                        isolate.factory().new_number_from_size(byte_length),
                    ),
                    AllocationType::Young,
                );
                rt::scoped!(shared_ptr<BackingStore>, backing_store = js_array_buffer.get_backing_store());
                let array_buffer_data: DirectHandle<Object, Handle<Object>> = if backing_store.to_bool() {
                    DirectHandle::<Object, Handle<Object>>::from_handle_number(
                        isolate.factory().new_number_from_uint_young(backing_store.id()),
                    )
                } else {
                    DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value())
                };
                result = ArrayList::add_object_object(
                    isolate,
                    result,
                    DirectHandle::from_handle_string(
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"[[ArrayBufferData]]".p(), AllocationType::Young),
                    ),
                    array_buffer_data,
                    AllocationType::Young,
                );
                let memory_symbol =
                    <DirectHandle<Symbol>>::from_handle(isolate.factory().array_buffer_wasm_memory_symbol());
                let memory_object =
                    DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                        isolate,
                        DirectHandle::from_direct_handle_js_array_buffer(js_array_buffer),
                        DirectHandle::from_direct_handle_symbol(memory_symbol),
                        AllowAllocation::new(true),
                    ));
                if !is_undefined_object(memory_object.deref_object()) {
                    result = ArrayList::add_object_object(
                        isolate,
                        result,
                        DirectHandle::from_handle_string(
                            isolate
                                .factory()
                                .new_string_from_ascii_checked(c"[[WebAssemblyMemory]]".p(), AllocationType::Young),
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
                cast::<WasmInstanceObject, Object, _, _>(object),
            );
        } else if is_wasm_module_object(object.deref_object()) {
            result = add_wasm_module_object_internal_properties(
                isolate,
                result,
                cast::<WasmModuleObject, Object, _, _>(object),
            );
        } else if is_wasm_table_object(object.deref_object()) {
            result = add_wasm_table_object_internal_properties(
                isolate,
                result,
                cast::<WasmTableObject, Object, _, _>(object),
            );
        }
        MaybeHandle::from_handle(isolate.factory().new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(ArrayList::to_fixed_array(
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
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_generator_scope_count_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_generator_scope_count_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    if !is_js_generator_object(args.index(0)) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // Check arguments.
    let gen_ = args.at::<JSGeneratorObject, Handle_2<JSGeneratorObject>>(0);
    // Only inspect suspended generator scopes.
    if !gen_.is_suspended() {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // Count the visible scopes.
    let mut n: i32 = 0;
    {
        rt::object!(it = ScopeIterator::construct_with_generator(isolate, gen_));
        while !it.done() {
            n = n.wrapping_add(1);
            it.next();
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(n).base)
}

pub unsafe fn runtime_get_generator_scope_details(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_generator_scope_details_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_generator_scope_details_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    if !is_js_generator_object(args.index(0)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Check arguments.
    let gen_ = args.at::<JSGeneratorObject, Handle_2<JSGeneratorObject>>(0);
    let index = number_to_int32(args.index(1));
    // Only inspect suspended generator scopes.
    if !gen_.is_suspended() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Find the requested scope.
    let mut n: i32 = 0;
    rt::object!(it = ScopeIterator::construct_with_generator(isolate, gen_));
    while !it.done() && n < index {
        n += 1;
        it.next();
    }
    if it.done() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(it.materialize_scope_details().deref().base.base)
}

pub unsafe fn set_scope_variable_value(
    it: Ptr<ScopeIterator>,
    index: i32,
    variable_name: Handle_2<String>,
    new_value: DirectHandle<Object, Handle<Object>>,
) -> bool {
    let mut n: i32 = 0;
    while !it.done() && n < index {
        n += 1;
        it.next();
    }
    if it.done() {
        return false;
    }
    it.set_variable_value(variable_name, new_value)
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
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Change variable value in closure or local scope
    // args[0]: number or JsFunction: break id or function
    // args[1]: number: scope index
    // args[2]: string: variable name
    // args[3]: object: new value
    //
    // Return true if success and false otherwise
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_generator_scope_variable_value_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_generator_scope_variable_value_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let gen_ = args.at::<JSGeneratorObject, Handle_2<JSGeneratorObject>>(0);
    let index = number_to_int32(args.index(1));
    let variable_name = args.at::<String, Handle_2<String>>(2);
    let new_value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(3));
    rt::object!(it = ScopeIterator::construct_with_generator(isolate, gen_));
    let res = set_scope_variable_value(it, index, variable_name, new_value);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(res).base.base.base)
}

pub unsafe fn runtime_get_break_locations(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_break_locations_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_break_locations_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    check!(isolate.debug().is_active(), c"isolate->debug()->is_active()");
    let fun = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let shared = <DirectHandle<SharedFunctionInfo>>::with_object(fun.shared(), isolate);
    // Find the number of break points
    let break_locations = Debug::get_source_break_locations(isolate, shared);
    if is_undefined_object(break_locations.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // Return array as JS array
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(cast::<FixedArray, Object, _, _>(break_locations)),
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
pub unsafe fn runtime_is_break_on_exception(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Returns the state of break on exceptions
    // args[0]: boolean indicating uncaught exceptions
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_break_on_exception_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_break_on_exception_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let type_arg = number_to_uint32(args.index(0));
    let type_ = ExceptionBreakType::from_raw(type_arg);
    let result = isolate.debug().is_break_on_exception(type_);
    TaggedObject::from_tagged_impl(Smi::from_int(result as i32).base)
}

/// Clear all stepping set by prepare_step.
pub unsafe fn runtime_clear_stepping(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Clear all stepping set by prepare_step.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_clear_stepping_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_clear_stepping_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    check!(isolate.debug().is_active(), c"isolate->debug()->is_active()");
    isolate.debug().clear_stepping();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_get_loaded_script_ids(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_get_loaded_script_ids_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_get_loaded_script_ids_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let instances: DirectHandle<FixedArray> = {
        rt::object!(debug_scope = DebugScope::construct(isolate.debug()));
        // Fill the script objects.
        isolate.debug().get_loaded_scripts()
    };
    // Convert the script objects to proper JS objects.
    let instances_len = *Ptr::to(&mut instances.ulength()).value_move();
    for i in 0..instances_len {
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, Object, _, Tagged<Script>>(instances.get(i)), isolate);
        instances.set(i, Smi::from_int(script.id()));
    }
    // Return result as a JS array.
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(instances),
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
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_function_get_inferred_name_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_get_inferred_name_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let f = args.index(0);
    if is_js_function(f) {
        return TaggedObject::from_tagged_impl(
            cast::<JSFunction, Object, _, Tagged<JSFunction>>(f).shared().inferred_name().base.base,
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base)
}

/// Performs a GC.
/// Presently, it only does a full GC.
pub unsafe fn runtime_collect_garbage(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Performs a GC.
    // Presently, it only does a full GC.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_collect_garbage_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_collect_garbage_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    isolate.heap_mut().precise_collect_all_garbage(
        GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
        GarbageCollectionReason::Runtime,
        NO_GC_CALLBACK_FLAGS,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn script_line_position(isolate: Ptr<Isolate>, script: DirectHandle<Script>, int_line: i32) -> i32 {
    if int_line < 0 {
        return -1;
    }
    let line = int_line as u32;
    if matches!(script.type_(), ScriptType::Wasm) {
        // Wasm positions are relative to the start of the module.
        return 0;
    }
    Script::init_line_ends(isolate, script);
    let line_ends_array = cast::<FixedArray, Union<Smi, FixedArray>, _, Tagged<FixedArray>>(script.line_ends());
    let line_count = *Ptr::to(&mut line_ends_array.ulength()).value_move();
    if line == 0 {
        return 0;
    }
    // If line == line_count, we return the first position beyond the last line.
    if line > line_count {
        return -1;
    }
    Smi::to_int(line_ends_array.get(line - 1)).wrapping_add(1)
}

pub unsafe fn script_line_position_with_offset(
    isolate: Ptr<Isolate>,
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
    if !Script::get_position_info_script(script, offset, info.p(), OffsetFlag::NoOffset) {
        return -1;
    }
    let total_line = info.line.wrapping_add(line);
    script_line_position(isolate, script, total_line)
}

pub unsafe fn get_js_position_info(
    script: DirectHandle<Script>,
    position: i32,
    offset_flag: OffsetFlag,
    isolate: Ptr<Isolate>,
) -> DirectHandle<Object, Handle<Object>> {
    let mut info = ScriptPositionInfo::new();
    if !Script::get_position_info_script(script, position, info.p(), offset_flag) {
        return DirectHandle::from_handle_null(isolate.factory().null_value());
    }
    let is_wasm_script = matches!(script.type_(), ScriptType::Wasm);
    let source_text = <DirectHandle<String>>::from_handle(if is_wasm_script {
        Handle_2::<String>::from_handle(isolate.factory().empty_string())
    } else {
        isolate.factory().new_sub_string_handle(
            handle(cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()), isolate),
            info.line_start as u32,
            info.line_end as u32,
        )
    });
    let jsinfo = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::from_handle_internalized_string(isolate.factory().script_string_2()),
        DirectHandle::from_direct_handle_script(script),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::from_handle_internalized_string(isolate.factory().position_string()),
        DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(position), isolate)),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::from_handle_internalized_string(isolate.factory().line_string()),
        DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(info.line), isolate)),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::from_handle_internalized_string(isolate.factory().column_string()),
        DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(info.column), isolate)),
        NONE,
    );
    JSObject::add_property(
        isolate,
        jsinfo,
        DirectHandle::from_handle_internalized_string(isolate.factory().source_text_string()),
        DirectHandle::from_direct_handle(source_text),
        NONE,
    );
    DirectHandle::from_direct_handle_js_object(jsinfo)
}

pub unsafe fn script_location_from_line(
    isolate: Ptr<Isolate>,
    script: DirectHandle<Script>,
    opt_line: DirectHandle<Object, Handle<Object>>,
    opt_column: DirectHandle<Object, Handle<Object>>,
    offset: i32,
) -> DirectHandle<Object, Handle<Object>> {
    // Line and column are possibly undefined and we need to handle these cases,
    // additionally subtracting corresponding offsets.

    let mut line: i32 = 0;
    if !is_null_or_undefined(opt_line.deref_object()) {
        check!(is_number(opt_line.deref_object()), c"IsNumber(*opt_line)");
        line = number_to_int32(opt_line.deref_object()).wrapping_sub(script.line_offset());
    }
    let mut column: i32 = 0;
    if !is_null_or_undefined(opt_column.deref_object()) {
        check!(is_number(opt_column.deref_object()), c"IsNumber(*opt_column)");
        column = number_to_int32(opt_column.deref_object());
        if line == 0 {
            column = column.wrapping_sub(script.column_offset());
        }
    }
    let line_position = script_line_position_with_offset(isolate, script, line, offset);
    if line_position < 0 || column < 0 {
        return DirectHandle::from_handle_null(isolate.factory().null_value());
    }
    get_js_position_info(script, line_position.wrapping_add(column), OffsetFlag::NoOffset, isolate)
}

/// Slow traversal over all scripts on the heap.
pub unsafe fn get_script_by_id(isolate: Ptr<Isolate>, needle: i32, result: Ptr<DirectHandle<Script>>) -> bool {
    rt::local!(iterator = ScriptIterator::construct(isolate));
    let mut script = iterator.next();
    while !script.base.is_null() {
        if script.id() == needle {
            *result.m() = direct_handle_tagged(script, isolate);
            return true;
        }
        script = iterator.next();
    }
    false
}

/// TODO(5530): Rename once conflicting function has been deleted.
pub unsafe fn runtime_script_location_from_line2(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(5530): Rename once conflicting function has been deleted.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_script_location_from_line2_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_script_location_from_line2_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let scriptid = number_to_int32(args.index(0));
    let opt_line = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let opt_column = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let offset = number_to_int32(args.index(3));
    let mut script = <DirectHandle<Script>>::new();
    check!(get_script_by_id(isolate, scriptid, script.p()), c"GetScriptById(isolate, scriptid, &script)");
    script_location_from_line(isolate, script, opt_line, opt_column, offset).deref_object()
}

/// On function call, depending on circumstances, prepare for stepping in,
/// or perform a side effect check.
pub unsafe fn runtime_debug_on_function_call(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // On function call, depending on circumstances, prepare for stepping in,
    // or perform a side effect check.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_on_function_call_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_on_function_call_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let fun = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    if isolate.debug().needs_check_on_function_call() {
        // Ensure that the callee will perform debug check on function call too.
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(fun.shared(), isolate);
        isolate.debug().deoptimize_function(shared);
        if matches!(isolate.debug_execution_mode(), ExecutionMode::SideEffects) {
            // Side-effect free evaluation always runs with breaks disabled, so
            // there is no need to prepare stepping, even if stepping or a pause on
            // the next function call was requested before the evaluation started.
            rt::dcheck!(isolate.debug().break_disabled());
            if !isolate.debug().perform_side_effect_check(fun, receiver) {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
        } else if isolate.debug().last_step_action() as i32 >= StepAction::StepInto as i32
            || isolate.debug().step_over_enters_functions()
            || isolate.debug().break_on_next_function_call()
        {
            isolate.debug().prepare_step_in(fun);
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Set one shot breakpoints for the suspended generator object.
pub unsafe fn runtime_debug_prepare_step_in_suspended_generator(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Set one shot breakpoints for the suspended generator object.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_prepare_step_in_suspended_generator_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_prepare_step_in_suspended_generator_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    isolate.debug().prepare_step_in_suspended_generator();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn make_range_object(isolate: Ptr<Isolate>, range: Ptr<CoverageBlock>) -> DirectHandle<JSObject> {
    let factory = isolate.factory();
    let start_string = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"start")));
    let end_string = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"end")));
    let count_string = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"count")));
    let range_obj = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
    JSObject::add_property(
        isolate,
        range_obj,
        DirectHandle::from_direct_handle(start_string),
        DirectHandle::from_handle_number(factory.new_number_from_int(range.start)),
        NONE,
    );
    JSObject::add_property(
        isolate,
        range_obj,
        DirectHandle::from_direct_handle(end_string),
        DirectHandle::from_handle_number(factory.new_number_from_int(range.end)),
        NONE,
    );
    JSObject::add_property(
        isolate,
        range_obj,
        DirectHandle::from_direct_handle(count_string),
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(range.count)),
        NONE,
    );
    range_obj
}

pub unsafe fn runtime_debug_collect_coverage(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_collect_coverage_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_collect_coverage_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // Collect coverage data.
    rt::scoped!(unique_ptr<Coverage, default_delete<Coverage>>, coverage = unique_ptr::<Coverage, default_delete<Coverage>>::new());
    if isolate.is_best_effort_code_coverage() {
        coverage.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Coverage::collect_best_effort(isolate)).0));
    } else {
        coverage.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Coverage::collect_precise(isolate)).0));
    }
    let factory = isolate.factory();
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = coverage.size() as i32;
    // Prepare property keys.
    let scripts_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        num_scripts as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let script_string = <DirectHandle<String>>::from_handle_internalized_string(factory.script_string_2());
    for i in 0..num_scripts {
        let script_data = coverage.at_mut(i as usize);
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(vector<CoverageBlock, allocator<CoverageBlock>>, ranges = vector::<CoverageBlock, allocator<CoverageBlock>>::new());
        let num_functions = script_data.functions.size() as i32;
        for j in 0..num_functions {
            let function_data = script_data.functions.index(j as usize);
            ranges.emplace_back_with_3_args(function_data.start, function_data.end, function_data.count);
            let mut k: usize = 0;
            while k < function_data.blocks.size() {
                let block_data = function_data.blocks.index(k);
                ranges.emplace_back_with_3_args(block_data.start, block_data.end, block_data.count);
                k += 1;
            }
        }
        let num_ranges = ranges.size() as i32;
        let ranges_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            num_ranges as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for j in 0..num_ranges {
            let range_object = make_range_object(isolate, ranges.index_mut(j as usize));
            ranges_array.set_value(
                j as u32,
                TaggedObject::from_tagged_impl(range_object.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let script_obj = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(ranges_array),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        ));
        JSObject::add_property(
            isolate,
            DirectHandle::from_direct_handle_js_array(script_obj),
            DirectHandle::from_direct_handle(script_string),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_string(direct_handle_tagged(
                script_data.script.source(),
                isolate,
            )),
            NONE,
        );
        scripts_array.set_value(i as u32, TaggedObject::from_tagged_impl(script_obj.deref().base.base), DEFAULT_MODE);
    }
    TaggedObject::from_tagged_impl(
        factory
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(scripts_array),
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
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_collect_wasm_coverage_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_collect_wasm_coverage_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // Collect Wasm coverage data.
    rt::scoped!(unique_ptr<Coverage, default_delete<Coverage>>, coverage = Coverage::collect_wasm_data(isolate));
    let factory = isolate.factory();
    // Turn the returned data structure into JavaScript.
    // Create an array of scripts.
    let num_scripts = coverage.size() as i32;
    let scripts_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        num_scripts as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..num_scripts {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let script_data = coverage.at_mut(i as usize);
        let script = script_data.script;
        // DCHECK_EQ(script->type(), Script::Type::Wasm);
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        rt::scoped!(vector<CoverageBlock, allocator<CoverageBlock>>, ranges = vector::<CoverageBlock, allocator<CoverageBlock>>::new());
        let num_functions = script_data.functions.size() as i32;
        let code_start = if num_functions > 0 {
            module.functions.index(module.num_imported_functions as usize).code.offset()
        } else {
            0u32
        } as i32;
        for j in 0..num_functions {
            let function_index = (module.num_imported_functions as i32).wrapping_add(j);
            let function_start_offset = module.functions.index(function_index as usize).code.offset();
            let function_data = script_data.functions.index(j as usize);
            let mut k: usize = 0;
            while k < function_data.blocks.size() {
                let block_data = function_data.blocks.index(k);
                ranges.emplace_back_with_3_args_2::<u32, u32, Ptr<u32>, _, _, _>(
                    function_start_offset.wrapping_sub(code_start as u32).wrapping_add(block_data.start as u32),
                    function_start_offset.wrapping_sub(code_start as u32).wrapping_add(block_data.end as u32),
                    block_data.count,
                );
                k += 1;
            }
        }
        let num_ranges = ranges.size() as i32;
        let ranges_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            num_ranges as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for j in 0..num_ranges {
            let range_object = make_range_object(isolate, ranges.index_mut(j as usize));
            ranges_array.set_value(
                j as u32,
                TaggedObject::from_tagged_impl(range_object.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let ranges_obj = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(ranges_array),
            ElementsKind::PACKED_ELEMENTS,
            AllocationType::Young,
        ));
        scripts_array.set_value(i as u32, TaggedObject::from_tagged_impl(ranges_obj.deref().base.base), DEFAULT_MODE);
    }
    TaggedObject::from_tagged_impl(
        factory
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(scripts_array),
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
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_toggle_precise_coverage_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_toggle_precise_coverage_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let enable = cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).to_bool(isolate);
    Coverage::select_mode(isolate, if enable { CoverageMode::PreciseCount } else { CoverageMode::BestEffort });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_debug_toggle_block_coverage(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_toggle_block_coverage_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_toggle_block_coverage_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let enable = cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).to_bool(isolate);
    Coverage::select_mode(isolate, if enable { CoverageMode::BlockCount } else { CoverageMode::BestEffort });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_inc_block_counter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_inc_block_counter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_inc_block_counter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Never called. See the inc_block_counter builtin instead.
    unreachable!()
}

pub unsafe fn runtime_debug_async_function_suspended(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_async_function_suspended_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_async_function_suspended_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK_EQ(4, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(0));
    let outer_promise = <DirectHandle<JSPromise>>::from_handle(args.at::<JSPromise, Handle_2<JSPromise>>(1));
    let reject_handler = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(2));
    let generator =
        <DirectHandle<JSGeneratorObject>>::from_handle(args.at::<JSGeneratorObject, Handle_2<JSGeneratorObject>>(3));
    // Allocate the throwaway promise and fire the appropriate init
    // hook for the throwaway promise (passing the {promise} as its
    // parent).
    let throwaway = <DirectHandle<JSPromise>>::from_handle(isolate.factory().new_js_promise_without_hook());
    let skip_frame_count: i32 = 1;
    isolate.on_async_function_suspended(throwaway, promise, skip_frame_count);
    // The Promise will be thrown away and not handled, but it
    // shouldn't trigger unhandled reject events as its work is done
    throwaway.set_has_handler(true);
    // Enable proper debug support for promises.
    if isolate.debug().is_active() {
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_function(reject_handler),
            DirectHandle::from_handle_symbol(isolate.factory().promise_forwarding_handler_symbol()),
            DirectHandle::from_handle_true(isolate.factory().true_value()),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
        // Mark the dependency to {outer_promise} in case the {throwaway}
        // Promise is found on the Promise stack
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_promise(throwaway),
            DirectHandle::from_handle_symbol(isolate.factory().promise_handled_by_symbol()),
            DirectHandle::from_direct_handle_js_promise(outer_promise),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
        let awaited_by_holder = <DirectHandle<WeakFixedArray>>::from_handle(
            isolate.factory().new_weak_fixed_array(1, AllocationType::Young),
        );
        awaited_by_holder.set_value(0, TaggedUnion::from_tagged_weak(make_weak(generator.deref())), DEFAULT_MODE);
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_promise(promise),
            DirectHandle::from_handle_symbol(isolate.factory().promise_awaited_by_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_weak_fixed_array(awaited_by_holder),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
    }
    TaggedObject::from_tagged_impl(throwaway.deref().base.base)
}

pub unsafe fn runtime_debug_promise_then(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_debug_promise_then_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_debug_promise_then_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let promise = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    if is_js_promise_heap_object(promise.deref().base) {
        isolate.on_promise_then(cast::<JSPromise, JSReceiver, _, _>(promise));
    }
    TaggedObject::from_tagged_impl(promise.deref().base.base)
}

pub unsafe fn runtime_profile_create_snapshot_data_blob(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_profile_create_snapshot_data_blob_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_profile_create_snapshot_data_blob_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // Used only by the test/memory/Memory.json benchmark. This creates a snapshot
    // blob and outputs various statistics around it.

    // DCHECK(v8_flags.profile_deserialization && v8_flags.serialization_statistics);
    disable_embedded_blob_refcounting();
    // We use this flag to tell the serializer not to finalize/seal RO space -
    // this already happened after deserializing the main Isolate.
    let blob =
        create_snapshot_data_blob_internal(FunctionCodeHandling::Clear, *NO_EMBEDDED_SOURCE.p(), SERIALIZER_FLAGS);
    if !blob.data.is_null() {
        rt::operator_delete_array(blob.data.cast::<rt::c_void>());
    }
    // Track the embedded blob size as well.
    let d = EmbeddedData::from_blob_with_isolate(isolate);
    printf(c"Embedded blob is %d bytes\n".p(), rt::va!(d.code_size().wrapping_add(d.data_size()) as i32));
    free_current_embedded_blob();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub static NO_EMBEDDED_SOURCE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::null());

/// We use this flag to tell the serializer not to finalize/seal RO space -
/// this already happened after deserializing the main Isolate.
pub const SERIALIZER_FLAGS: Flags<u32, u32, u32> =
    Flags::<u32, u32, u32> { mask: Snapshot::ALLOW_ACTIVE_ISOLATE_FOR_TESTING, _of: PhantomData };

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime_debug.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
