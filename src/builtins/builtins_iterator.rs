// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-inl.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::optional::{OptionalMoveBaseDisallowJavascriptExecution, optional, optional_2};
use crate::src::base::logging::v8_fatal;
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::numerics::safe_conversions::{StrictCast, StrictCast_2};
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_math::{
    BuiltinImplMathSumPreciseClosure, BuiltinImplMathSumPreciseClosure_2, BuiltinImplMathSumPreciseClosure_3, Call,
    Call_2,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{AllocationType, IterationKind, MAX_UINT32, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, DirectHandleHeapNumber, Handle, HandleScope, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    ElementsKind, is_bigint_typed_array_elements_kind, is_fast_elements_kind, is_holey_elements_kind,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_heap_number, is_js_array, is_js_array_iterator, is_js_function, is_js_receiver,
    is_js_set_value_iterator, is_js_typed_array_heap_object, is_ordered_hash_set,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_collection::JSSetIterator;
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    is_hash_table_hole_object, is_null_or_undefined, is_the_hole_object, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::runtime::runtime_debug::{
    RuntimeIterableForEachImplClosure, RuntimeIterableForEachImplClosure_2, RuntimeIterableForEachImplClosure_3,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;

/// Helper function to perform IteratorStep in C++.
/// Returns the result object (JSIteratorResult), or undefined if done.
/// https://tc39.es/ecma262/#sec-iteratorstep
#[inline]
pub unsafe fn iterator_step(
    isolate: *mut Isolate,
    iterator: DirectHandle<JSReceiver>,
    next_method: DirectHandle<Object>,
    iterator_result_map: DirectHandle<Map>,
) -> MaybeDirectHandle<JSReceiver> {
    // While the iteration with natively supported iterators is very efficient,
    // the following call to the generic next method has unfortunately about 30%
    // overhead over the CSA version in IteratorAssembler.
    let mut result = DirectHandle::<Object>::new();
    // 1. Let result be ? IteratorNext(iteratorRecord).
    if !Execution::call(
        isolate,
        next_method,
        DirectHandle::<Object>::from_direct_handle_js_receiver(iterator),
        ConstVector::<DirectHandle<Object>>::new(),
    )
    .to_direct_handle(&raw mut result)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if !is_js_receiver(result.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::IteratorResultNotAnObject,
                    result,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let result_obj = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(result);
    // 2. Let done be Completion(IteratorComplete(result)).
    let done: TaggedObject = if HeapObject::map(result_obj.arrow().arrow().arrow() as *const HeapObject)
        .base
        .base
        .eq(iterator_result_map.deref().base.base)
    {
        let iter_result =
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSIteratorResult>, JSIteratorResult, JSReceiver>(result_obj);
        JSIteratorResult::done(iter_result.arrow().arrow().arrow())
    } else {
        let mut done_handle = DirectHandle::<Object>::new();
        if !Object::get_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(result_obj),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::done_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to_direct_handle(&raw mut done_handle)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        done_handle.deref_object()
    };
    // 5. If done is true, then
    //    a. Set iteratorRecord.[[Done]] to true.
    //    b. Return done.
    if Object::boolean_value::<Isolate>(done, isolate) {
        return MaybeDirectHandle::new();
    }
    // 6. Return result.
    MaybeDirectHandle::from_direct_handle(result_obj)
}

/// https://tc39.es/ecma262/#sec-iteratorclose
#[inline]
pub unsafe fn iterator_close(isolate: *mut Isolate, iterator: DirectHandle<JSReceiver>) {
    let mut completion_exception = DirectHandle::<Object>::new();
    let mut completion_message = DirectHandle::<Object>::new();
    let has_completion_exception = Isolate::has_exception(isolate);
    if has_completion_exception {
        if Isolate::is_execution_terminating(isolate) {
            // Don't swallow the termination exception.
            return;
        }
        completion_exception =
            DirectHandle::<Object>::from_handle(handle::<TaggedObject, Object>(Isolate::exception(isolate), isolate));
        completion_message = DirectHandle::<Object>::from_handle(handle::<TaggedObject, Object>(
            Isolate::pending_message(isolate),
            isolate,
        ));
        Isolate::clear_exception(isolate);
        Isolate::clear_pending_message(isolate);
    }
    // 3. Let innerResult be GetMethod(iterator, "return").
    let mut return_method = DirectHandle::<Object>::new();
    if Object::get_property_isolate(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(iterator),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::return_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .to_handle_direct_handle(&raw mut return_method)
        && !is_null_or_undefined(return_method.deref_object())
    {
        // 4. If innerResult.[[Type]] is normal, then
        //   a. Let return be innerResult.[[Value]].
        //   b. If return is undefined, return Completion(completion).
        //   c. Set innerResult to Call(return, iterator).
        let mut inner_result = DirectHandle::<Object>::new();
        if Execution::call(
            isolate,
            return_method,
            DirectHandle::<Object>::from_direct_handle_js_receiver(iterator),
            ConstVector::<DirectHandle<Object>>::new(),
        )
        .to_handle_direct_handle(&raw mut inner_result)
        {
            // 7. If innerResult.[[Value]] is not an Object, throw a TypeError
            // exception.
            if !has_completion_exception && !is_js_receiver(inner_result.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_internalized_string(
                            Isolate::factory(isolate),
                            MessageTemplate::CalledOnNonObject,
                            FactoryBase::<Factory>::return_string::<Isolate>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
        }
    }
    // 5. If completion is a throw completion, return ? completion.
    // 6. If innerResult is a throw completion, return ? innerResult.
    if has_completion_exception && !Isolate::is_execution_terminating(isolate) {
        Isolate::set_exception(isolate, completion_exception.deref_object());
        Isolate::set_pending_message(isolate, completion_message.deref_object());
    }
}

#[inline]
pub unsafe fn close_fresh_array_iterator(
    isolate: *mut Isolate,
    iterated_object: DirectHandle<JSReceiver>,
    next_index: f64,
) {
    let map = DirectHandle::<Map>::with_object(
        Context::initial_array_iterator_map(Isolate::native_context(isolate).arrow().arrow() as *const Context),
        isolate,
    );
    let next_index_obj = DirectHandleHeapNumber::from_handle(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        next_index,
    ));
    let iterator = DirectHandle::<JSArrayIterator>::from_handle(cast::<
        Handle<JSObject>,
        Handle<JSArrayIterator>,
        JSArrayIterator,
        JSObject,
    >(Factory::new_js_object_from_map(
        Isolate::factory(isolate),
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    )));
    JSArrayIterator::set_iterated_object(
        iterator.arrow().arrow().arrow(),
        iterated_object.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSArrayIterator::set_next_index(
        iterator.arrow().arrow().arrow(),
        next_index_obj.deref_3(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSArrayIterator::set_kind(iterator.arrow().arrow().arrow(), IterationKind::Values);
    iterator_close(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_array_iterator(iterator));
}

/// Helper for iterating over an iterable, with fast paths for iterables.
/// Note: kAllowJSExecution allows the visitors to run JS code, but disables some
/// of the fast cases.
/// * The int_visitor will be used for Number values on SMI_ELEMENTS arrays and
///   integral TypedArrays where the values fit into a machine integer.
/// * The double_visitor will be used for any other Number.
/// * The generic_visitor will be used for any non-Number value.
/// * The optional max_count_out returns an upper bound on many iterations were
///   performed. Deleted elements or holes might still be counted.
/// * The optional max_count limits the number of iterations. It currently only
///   supports limits above the largest uint32.
pub unsafe fn iterable_for_each_no_allow_js_execution(
    isolate: *mut Isolate,
    items: DirectHandle<Object>,
    int_visitor: BuiltinImplMathSumPreciseClosure_2,
    mut double_visitor: BuiltinImplMathSumPreciseClosure,
    mut generic_visitor: BuiltinImplMathSumPreciseClosure_3,
    max_count_out: *mut usize,
    mut max_count: optional<usize>,
) -> MaybeDirectHandle<Object> {
    let dispatch = IterableForEachClosureBuiltinImplMathSumPreciseClosure {
        double_visitor: &raw mut double_visitor,
        generic_visitor: &raw mut generic_visitor,
        _of: std::marker::PhantomData,
    };
    // TODO(olivf): Support a smaller limit. Needs additional counting in the case
    // of holey arrays and deleted set elements.
    // Fast path for JSArray.
    // This corresponds to an optimized version of
    // CreateListIteratorRecord/IteratorNext for arrays where we know the length
    // and elements layout.
    // This is only used if the callback does not allow JS execution as it does
    // not handle resizing.
    if is_js_array(items.deref_object()) && Protectors::is_array_iterator_lookup_chain_intact(isolate) {
        let array = casting::cast::<DirectHandle<Object>, DirectHandle<JSArray>, JSArray, Object>(items);
        let kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
        // TODO(olivf): Move this as a helper into ElementsAccessor.
        // Holey arrays are only supported if there are no properties on the lookup
        // chain. This is approximated by checking for the array prototype and
        // ensuring it has not elements.
        if is_fast_elements_kind(kind)
            && JSArray::has_array_prototype(array.arrow().arrow().arrow(), isolate)
            && (!is_holey_elements_kind(kind) || Protectors::is_no_elements_intact(isolate))
        {
            let elements = DirectHandle::<FixedArrayBase>::with_object(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                isolate,
            );
            let mut len: u32 = 0;
            if Object::to_uint32(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut len) {
                if !max_count_out.is_null() {
                    *max_count_out = len as usize;
                }
                if len == 0 {
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                let mut i: u32 = 0;
                {
                    rt::object!(no_js = DisallowJavascriptExecution::construct());
                    if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                        let smi_elements = casting::cast::<
                            DirectHandle<FixedArrayBase>,
                            DirectHandle<FixedArray>,
                            FixedArray,
                            FixedArrayBase,
                        >(elements);
                        while i < len {
                            let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                smi_elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            );
                            if !BuiltinImplMathSumPreciseClosure_2::call(&raw const int_visitor, Smi::to_int(obj)) {
                                break;
                            }
                            i += 1;
                        }
                    } else if matches!(kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
                        let smi_elements = casting::cast::<
                            DirectHandle<FixedArrayBase>,
                            DirectHandle<FixedArray>,
                            FixedArray,
                            FixedArrayBase,
                        >(elements);
                        while i < len {
                            let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                smi_elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            );
                            if is_the_hole_object(obj) {
                                if !BuiltinImplMathSumPreciseClosure_3::call(
                                    &raw const generic_visitor,
                                    DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                        isolate,
                                        RootIndex::UndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else if !BuiltinImplMathSumPreciseClosure_2::call(
                                &raw const int_visitor,
                                Smi::to_int(obj),
                            ) {
                                break;
                            }
                            i += 1;
                        }
                    } else if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                        let double_elements = casting::cast::<
                            DirectHandle<FixedArrayBase>,
                            DirectHandle<FixedDoubleArray>,
                            FixedDoubleArray,
                            FixedArrayBase,
                        >(elements);
                        while i < len {
                            if !BuiltinImplMathSumPreciseClosure::call(
                                &raw const double_visitor,
                                FixedDoubleArray::get_scalar(double_elements.arrow().arrow().arrow(), i),
                            ) {
                                break;
                            }
                            i += 1;
                        }
                    } else if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                        let double_elements = casting::cast::<
                            DirectHandle<FixedArrayBase>,
                            DirectHandle<FixedDoubleArray>,
                            FixedDoubleArray,
                            FixedArrayBase,
                        >(elements);
                        while i < len {
                            // V8_ENABLE_UNDEFINED_DOUBLE
                            if FixedDoubleArray::is_the_hole(double_elements.arrow().arrow().arrow(), i)
                                || FixedDoubleArray::is_undefined(double_elements.arrow().arrow().arrow(), i)
                            {
                                if !BuiltinImplMathSumPreciseClosure_3::call(
                                    &raw const generic_visitor,
                                    DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                        isolate,
                                        RootIndex::UndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else if !BuiltinImplMathSumPreciseClosure::call(
                                &raw const double_visitor,
                                FixedDoubleArray::get_scalar(double_elements.arrow().arrow().arrow(), i),
                            ) {
                                break;
                            }
                            i += 1;
                        }
                    } else {
                        let fast_elements = casting::cast::<
                            DirectHandle<FixedArrayBase>,
                            DirectHandle<FixedArray>,
                            FixedArray,
                            FixedArrayBase,
                        >(elements);
                        let mut obj_handle = DirectHandle::<Object>::with_object_object(
                            TaggedObject::from_tagged_impl(Smi::zero().base),
                            isolate,
                        );
                        while i < len {
                            let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                fast_elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            );
                            if is_the_hole_object(obj) {
                                if !BuiltinImplMathSumPreciseClosure_3::call(
                                    &raw const generic_visitor,
                                    DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                        isolate,
                                        RootIndex::UndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else {
                                DirectHandle::<Object>::set_value::<TaggedObject>(&raw mut obj_handle, obj);
                                if !IterableForEachClosureBuiltinImplMathSumPreciseClosure::call(
                                    &raw const dispatch,
                                    obj_handle,
                                ) {
                                    break;
                                }
                            }
                            i += 1;
                        }
                    }
                }
                if i < len {
                    close_fresh_array_iterator(
                        isolate,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                        (i + 1) as f64,
                    );
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                    isolate,
                    RootIndex::UndefinedValue,
                ));
            }
        }
    }
    // Slow path: Iterator protocol.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    if !Object::to_object_object_direct_handle(isolate, items, std::ptr::null::<i8>()).to(&raw mut receiver) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle::<Object>::new();
    if !Object::get_method(
        isolate,
        receiver,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
    )
    .to(&raw mut iterator_fn)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if is_js_typed_array_heap_object(receiver.deref().base)
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && is_js_function(iterator_fn.deref_object())
    {
        let func = casting::cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(iterator_fn);
        if JSFunction::native_context(func.arrow().arrow().arrow())
            .base
            .base
            .eq(Isolate::native_context(isolate).deref().base.base)
            && Builtins::code(Isolate::builtins(isolate), builtin::TypedArrayPrototypeValues).base.base.safe_equals(
                JSFunction::code(func.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)).base.base,
            )
        {
            let typed_array =
                casting::cast::<DirectHandle<JSReceiver>, DirectHandle<JSTypedArray>, JSTypedArray, JSReceiver>(
                    receiver,
                );
            let kind = JSObject::get_elements_kind(typed_array.arrow().arrow().arrow() as *const JSObject);
            let mut out_of_bounds = false;
            let mut len =
                JSTypedArray::get_length_or_out_of_bounds(typed_array.arrow().arrow().arrow(), &raw mut out_of_bounds);
            if out_of_bounds
                || JSArrayBufferView::was_detached(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView)
            {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TypedArrayDetachedErrorOperation,
                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                c"iteration".as_ptr(),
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
                return MaybeDirectHandle::new();
            }
            if !max_count_out.is_null() {
                *max_count_out = len;
            }
            let is_resizable = false;
            match kind {
                ElementsKind::UINT8_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u8>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure_2::call(
                            &raw const int_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_2::call::<u8>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::INT8_ELEMENTS | ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<i8>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i * size_of::<i8>()),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure_2::call(
                            &raw const int_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_2::call::<i8>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::UINT16_ELEMENTS | ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u16>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure_2::call(
                            &raw const int_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_2::call::<u16>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::INT16_ELEMENTS | ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<i16>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure_2::call(
                            &raw const int_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_2::call::<i16>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::UINT32_ELEMENTS | ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u32>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_3 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure::call(
                            &raw const double_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_3::call::<u32>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::INT32_ELEMENTS | ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<i32>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure_2::call(
                            &raw const int_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_2::call_i32(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => {}
                ElementsKind::BIGINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => {}
                ElementsKind::UINT8_CLAMPED_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u8>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure_2::call(
                            &raw const int_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_2::call::<u8>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::FLOAT32_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<f32>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_3 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure::call(
                            &raw const double_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_3::call::<f32>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::FLOAT64_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<f64>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = IterableForEachClosureBuiltinImplMathSumPreciseClosure_3 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !BuiltinImplMathSumPreciseClosure::call(
                            &raw const double_visitor,
                            IterableForEachClosureBuiltinImplMathSumPreciseClosure_3::call::<f64>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::FLOAT16_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u16>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !BuiltinImplMathSumPreciseClosure::call(
                            &raw const double_visitor,
                            fp16_ieee_to_fp32_value(val) as f64,
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                _ => {}
            }
        }
    }
    if is_undefined_object(iterator_fn.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<JSReceiver>, JSReceiver>(
                    Isolate::factory(isolate),
                    MessageTemplate::NotIterable,
                    receiver,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut iterator_obj = DirectHandle::<Object>::new();
    assign_return_on_exception!(
        &raw mut iterator_obj,
        Execution::call(
            isolate,
            iterator_fn,
            DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
            ConstVector::<DirectHandle<Object>>::new()
        )
    );
    if !is_js_receiver(iterator_obj.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::NotAnIterator,
                    iterator_obj,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let iterator = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(iterator_obj);
    // Medium fast path for JSArrayIterator.
    if is_js_array_iterator(iterator.deref().base)
        && Map::prototype(HeapObject::map(iterator.arrow().arrow().arrow() as *const HeapObject).arrow()).base.base.eq(
            Context::initial_array_iterator_prototype(
                Isolate::native_context(isolate).arrow().arrow() as *const Context
            )
            .base
            .base,
        )
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && Protectors::is_no_elements_intact(isolate)
    {
        let array_iterator =
            casting::cast::<DirectHandle<JSReceiver>, DirectHandle<JSArrayIterator>, JSArrayIterator, JSReceiver>(
                iterator,
            );
        if matches!(JSArrayIterator::kind(array_iterator.arrow().arrow().arrow()), IterationKind::Values) {
            let iterated_object = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    JSArrayIterator::iterated_object(array_iterator.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            if is_js_array(iterated_object.deref_object()) {
                let array =
                    casting::cast::<DirectHandle<Object>, DirectHandle<JSArray>, JSArray, Object>(iterated_object);
                let kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if is_fast_elements_kind(kind)
                    && (!is_holey_elements_kind(kind)
                        || JSArray::has_array_prototype(array.arrow().arrow().arrow(), isolate))
                {
                    let elements =
                        DirectHandle::<FixedArrayBase>::from_handle(handle::<Tagged<FixedArrayBase>, FixedArrayBase>(
                            JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                            isolate,
                        ));
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let switch_to_protocol = false;
                    if Object::to_uint32(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut len)
                        && Object::to_uint32(
                            JSArrayIterator::next_index(array_iterator.arrow().arrow().arrow()).base,
                            &raw mut current_index,
                        )
                    {
                        if !max_count_out.is_null() {
                            *max_count_out = len as usize;
                        }
                        let mut obj_handle = DirectHandle::<Object>::with_object_object(
                            TaggedObject::from_tagged_impl(Smi::zero().base),
                            isolate,
                        );
                        {
                            rt::scoped!(optional_2<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>, no_js = optional_2::<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>::new());
                            optional_2::<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>::emplace_0_3(&raw mut no_js);
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                                    let smi_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedArray>,
                                        FixedArray,
                                        FixedArrayBase,
                                    >(elements);
                                    let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                        smi_elements.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<FixedArray, Object>,
                                        current_index,
                                    );
                                    if !BuiltinImplMathSumPreciseClosure_2::call(
                                        &raw const int_visitor,
                                        Smi::to_int(obj),
                                    ) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
                                    let smi_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedArray>,
                                        FixedArray,
                                        FixedArrayBase,
                                    >(elements);
                                    let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                        smi_elements.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<FixedArray, Object>,
                                        current_index,
                                    );
                                    if is_the_hole_object(obj) {
                                        if !BuiltinImplMathSumPreciseClosure_3::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                                isolate,
                                                RootIndex::UndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !BuiltinImplMathSumPreciseClosure_2::call(
                                        &raw const int_visitor,
                                        Smi::to_int(obj),
                                    ) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedDoubleArray>,
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                    >(elements);
                                    if !BuiltinImplMathSumPreciseClosure::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.arrow().arrow().arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedDoubleArray>,
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                    >(elements);
                                    // V8_ENABLE_UNDEFINED_DOUBLE
                                    if FixedDoubleArray::is_the_hole(
                                        double_elements.arrow().arrow().arrow(),
                                        current_index,
                                    ) || FixedDoubleArray::is_undefined(
                                        double_elements.arrow().arrow().arrow(),
                                        current_index,
                                    ) {
                                        if !BuiltinImplMathSumPreciseClosure_3::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                                isolate,
                                                RootIndex::UndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !BuiltinImplMathSumPreciseClosure::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.arrow().arrow().arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else {
                                    let fast_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedArray>,
                                        FixedArray,
                                        FixedArrayBase,
                                    >(elements);
                                    let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                        fast_elements.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<FixedArray, Object>,
                                        current_index,
                                    );
                                    if is_the_hole_object(obj) {
                                        if !BuiltinImplMathSumPreciseClosure_3::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                                isolate,
                                                RootIndex::UndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else {
                                        DirectHandle::<Object>::set_value::<TaggedObject>(&raw mut obj_handle, obj);
                                        if !IterableForEachClosureBuiltinImplMathSumPreciseClosure::call(
                                            &raw const dispatch,
                                            obj_handle,
                                        ) {
                                            break;
                                        }
                                    }
                                }
                                current_index = current_index.wrapping_add(1);
                            }
                        }
                        if switch_to_protocol || current_index < len {
                            if !switch_to_protocol {
                                let num = FactoryBase::<Factory>::new_number_from_uint::<
                                    Isolate,
                                    { AllocationType::Young as u8 },
                                >(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    current_index.wrapping_add(1),
                                );
                                JSArrayIterator::set_next_index(
                                    array_iterator.arrow().arrow().arrow(),
                                    num.deref_3(),
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                );
                                iterator_close(isolate, iterator);
                                return MaybeDirectHandle::new();
                            }
                            // We had to abandon optimized iteration. Fall through and
                            // continue normal iteration.
                        } else {
                            let num = FactoryBase::<Factory>::new_number_from_uint::<
                                Isolate,
                                { AllocationType::Young as u8 },
                            >(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>, MAX_UINT32
                            );
                            JSArrayIterator::set_next_index(
                                array_iterator.arrow().arrow().arrow(),
                                num.deref_3(),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                            return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                                isolate,
                                RootIndex::UndefinedValue,
                            ));
                        }
                    }
                }
            }
        }
    }
    // Medium fast path for JSSetValueIterator.
    if is_js_set_value_iterator(iterator.deref().base)
        && Map::prototype(HeapObject::map(iterator.arrow().arrow().arrow() as *const HeapObject).arrow()).base.base.eq(
            Context::initial_set_iterator_prototype(Isolate::native_context(isolate).arrow().arrow() as *const Context)
                .base
                .base,
        )
        && Protectors::is_set_iterator_lookup_chain_intact(isolate)
    {
        let set_iterator =
            casting::cast::<DirectHandle<JSReceiver>, DirectHandle<JSSetIterator>, JSSetIterator, JSReceiver>(iterator);
        let table_obj = DirectHandle::<Object>::with_object_object(
            JSCollectionIterator::table(set_iterator.arrow().arrow().arrow() as *const JSCollectionIterator),
            isolate,
        );
        if is_ordered_hash_set(table_obj.deref_object()) {
            let table =
                casting::cast::<DirectHandle<Object>, DirectHandle<OrderedHashSet>, OrderedHashSet, Object>(table_obj);
            if !OrderedHashTable::<OrderedHashSet, 1>::is_obsolete::<{ OrderedHashSet::PREFIX_SIZE }>(
                table.arrow().arrow().arrow() as *mut OrderedHashTable<OrderedHashSet, 1>,
            ) {
                let capacity = OrderedHashTable::<OrderedHashSet, 1>::used_capacity(
                    table.arrow().arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
                );
                if !max_count_out.is_null() {
                    *max_count_out = capacity as usize;
                }
                let mut current_index = Smi::to_int(JSCollectionIterator::index(
                    set_iterator.arrow().arrow().arrow() as *const JSCollectionIterator
                ));
                let mut key_handle = DirectHandle::<Object>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::zero().base),
                    isolate,
                );
                {
                    rt::object!(no_js = DisallowJavascriptExecution::construct());
                    while current_index < capacity {
                        let entry = InternalIndex::new(current_index as usize);
                        let key = OrderedHashTable::<OrderedHashSet, 1>::key_at::<
                            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                        >(
                            table.arrow().arrow().arrow() as *mut OrderedHashTable<OrderedHashSet, 1>, entry
                        );
                        if !is_hash_table_hole_object(key) {
                            DirectHandle::<Object>::set_value::<TaggedObject>(&raw mut key_handle, key);
                            if !IterableForEachClosureBuiltinImplMathSumPreciseClosure::call(
                                &raw const dispatch,
                                key_handle,
                            ) {
                                break;
                            }
                        }
                        current_index += 1;
                    }
                }
                if current_index < capacity {
                    JSCollectionIterator::set_index(
                        set_iterator.arrow().arrow().arrow() as *mut JSCollectionIterator,
                        TaggedObject::from_tagged_impl(Smi::from_int(current_index + 1).base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    iterator_close(isolate, iterator);
                    return MaybeDirectHandle::new();
                }
                JSCollectionIterator::set_table(
                    set_iterator.arrow().arrow().arrow() as *mut JSCollectionIterator,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).empty_ordered_hash_set().base.base.base,
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                    isolate,
                    RootIndex::UndefinedValue,
                ));
            }
        }
    }
    let mut next_method = DirectHandle::<Object>::new();
    assign_return_on_exception!(
        &raw mut next_method,
        Object::get_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(iterator),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::next_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    let mut count: usize = 0;
    let iterator_result_map = DirectHandle::<Map>::with_object(
        Context::iterator_result_map(Isolate::native_context(isolate).arrow().arrow() as *const Context),
        isolate,
    );
    // Create a new handle so we can reuse it.
    let mut next_value_handle =
        DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = iterator_step(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::new();
            }
            // Done
            break;
        }
        let result_obj = result.to_handle_checked();
        if HeapObject::map(result_obj.arrow().arrow().arrow() as *const HeapObject)
            .base
            .base
            .eq(iterator_result_map.deref().base.base)
        {
            let iter_result = casting::cast::<
                DirectHandle<JSReceiver>,
                DirectHandle<JSIteratorResult>,
                JSIteratorResult,
                JSReceiver,
            >(result_obj);
            DirectHandle::<Object>::set_value::<TaggedObject>(
                &raw mut next_value_handle,
                JSIteratorResult::value(iter_result.arrow().arrow().arrow()),
            );
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle::<Object>::new();
            assign_return_on_exception!(
                &raw mut value_handle,
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(result_obj),
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ))
                )
            );
            DirectHandle::<Object>::set_value::<TaggedObject>(&raw mut next_value_handle, value_handle.deref_object());
        }
        if max_count.base.base.base.base.base.has_value() {
            count = count.wrapping_add(1);
            if count > *optional::<usize>::deref_mut(&raw mut max_count) {
                if !max_count_out.is_null() {
                    *max_count_out = count;
                }
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::StackOverflow)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                iterator_close(isolate, iterator);
                return MaybeDirectHandle::new();
            }
        }
        if !IterableForEachClosureBuiltinImplMathSumPreciseClosure::call(&raw const dispatch, next_value_handle) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            iterator_close(isolate, iterator);
            return MaybeDirectHandle::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out = count;
    }
    MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(isolate, RootIndex::UndefinedValue))
}

pub unsafe fn iterable_for_each_allow_js_execution(
    isolate: *mut Isolate,
    items: DirectHandle<Object>,
    int_visitor: RuntimeIterableForEachImplClosure_3,
    mut double_visitor: RuntimeIterableForEachImplClosure,
    mut generic_visitor: RuntimeIterableForEachImplClosure_2,
    max_count_out: *mut usize,
    mut max_count: optional<usize>,
) -> MaybeDirectHandle<Object> {
    let dispatch = IterableForEachClosureRuntimeIterableForEachImplClosure {
        double_visitor: &raw mut double_visitor,
        generic_visitor: &raw mut generic_visitor,
        _of: std::marker::PhantomData,
    };
    // TODO(olivf): Support a smaller limit. Needs additional counting in the case
    // of holey arrays and deleted set elements.
    // Fast path for JSArray.
    // This corresponds to an optimized version of
    // CreateListIteratorRecord/IteratorNext for arrays where we know the length
    // and elements layout.
    // This is only used if the callback does not allow JS execution as it does
    // not handle resizing.
    // Slow path: Iterator protocol.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    if !Object::to_object_object_direct_handle(isolate, items, std::ptr::null::<i8>()).to(&raw mut receiver) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle::<Object>::new();
    if !Object::get_method(
        isolate,
        receiver,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
    )
    .to(&raw mut iterator_fn)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if is_js_typed_array_heap_object(receiver.deref().base)
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && is_js_function(iterator_fn.deref_object())
    {
        let func = casting::cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(iterator_fn);
        if JSFunction::native_context(func.arrow().arrow().arrow())
            .base
            .base
            .eq(Isolate::native_context(isolate).deref().base.base)
            && Builtins::code(Isolate::builtins(isolate), builtin::TypedArrayPrototypeValues).base.base.safe_equals(
                JSFunction::code(func.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)).base.base,
            )
        {
            let typed_array =
                casting::cast::<DirectHandle<JSReceiver>, DirectHandle<JSTypedArray>, JSTypedArray, JSReceiver>(
                    receiver,
                );
            let kind = JSObject::get_elements_kind(typed_array.arrow().arrow().arrow() as *const JSObject);
            let mut out_of_bounds = false;
            let mut len =
                JSTypedArray::get_length_or_out_of_bounds(typed_array.arrow().arrow().arrow(), &raw mut out_of_bounds);
            if out_of_bounds
                || JSArrayBufferView::was_detached(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView)
            {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TypedArrayDetachedErrorOperation,
                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                c"iteration".as_ptr(),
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
                return MaybeDirectHandle::new();
            }
            if !max_count_out.is_null() {
                *max_count_out = len;
            }
            let is_resizable =
                JSArrayBufferView::is_variable_length(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView);
            match kind {
                ElementsKind::UINT8_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u8>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure_3::call(
                            &raw const int_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_2::call::<u8>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::INT8_ELEMENTS | ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<i8>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i * size_of::<i8>()),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure_3::call(
                            &raw const int_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_2::call::<i8>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::UINT16_ELEMENTS | ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u16>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure_3::call(
                            &raw const int_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_2::call::<u16>(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::INT16_ELEMENTS | ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<i16>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure_3::call(
                            &raw const int_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_2::call::<i16>(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::UINT32_ELEMENTS | ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u32>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_3 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure::call(
                            &raw const double_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_3::call::<u32>(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::INT32_ELEMENTS | ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<i32>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure_3::call(
                            &raw const int_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_2::call_i32(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => {}
                ElementsKind::BIGINT64_ELEMENTS | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => {}
                ElementsKind::UINT8_CLAMPED_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u8>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_2 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure_3::call(
                            &raw const int_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_2::call::<u8>(&raw const cast, val),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::FLOAT32_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<f32>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_3 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure::call(
                            &raw const double_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_3::call::<f32>(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::FLOAT64_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<f64>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = IterableForEachClosureRuntimeIterableForEachImplClosure_3 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !RuntimeIterableForEachImplClosure::call(
                            &raw const double_visitor,
                            IterableForEachClosureRuntimeIterableForEachImplClosure_3::call::<f64>(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                ElementsKind::FLOAT16_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *optional::<usize>::deref_mut(&raw mut max_count)) {
                        let val = read_unaligned_value::<u16>(
                            (JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !RuntimeIterableForEachImplClosure::call(
                            &raw const double_visitor,
                            fp16_ieee_to_fp32_value(val) as f64,
                        ) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::get_length_or_out_of_bounds(
                                typed_array.arrow().arrow().arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::was_detached(
                                typed_array.arrow().arrow().arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    Factory::new_type_error_with_args_string(
                                        Isolate::factory(isolate),
                                        MessageTemplate::TypedArrayDetachedErrorOperation,
                                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                        isolate,
                        RootIndex::UndefinedValue,
                    ));
                }
                _ => {}
            }
        }
    }
    if is_undefined_object(iterator_fn.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<JSReceiver>, JSReceiver>(
                    Isolate::factory(isolate),
                    MessageTemplate::NotIterable,
                    receiver,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut iterator_obj = DirectHandle::<Object>::new();
    assign_return_on_exception!(
        &raw mut iterator_obj,
        Execution::call(
            isolate,
            iterator_fn,
            DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
            ConstVector::<DirectHandle<Object>>::new()
        )
    );
    if !is_js_receiver(iterator_obj.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::NotAnIterator,
                    iterator_obj,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let iterator = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(iterator_obj);
    // Medium fast path for JSArrayIterator.
    if is_js_array_iterator(iterator.deref().base)
        && Map::prototype(HeapObject::map(iterator.arrow().arrow().arrow() as *const HeapObject).arrow()).base.base.eq(
            Context::initial_array_iterator_prototype(
                Isolate::native_context(isolate).arrow().arrow() as *const Context
            )
            .base
            .base,
        )
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && Protectors::is_no_elements_intact(isolate)
    {
        let array_iterator =
            casting::cast::<DirectHandle<JSReceiver>, DirectHandle<JSArrayIterator>, JSArrayIterator, JSReceiver>(
                iterator,
            );
        if matches!(JSArrayIterator::kind(array_iterator.arrow().arrow().arrow()), IterationKind::Values) {
            let iterated_object = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    JSArrayIterator::iterated_object(array_iterator.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            if is_js_array(iterated_object.deref_object()) {
                let array =
                    casting::cast::<DirectHandle<Object>, DirectHandle<JSArray>, JSArray, Object>(iterated_object);
                let kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if is_fast_elements_kind(kind)
                    && (!is_holey_elements_kind(kind)
                        || JSArray::has_array_prototype(array.arrow().arrow().arrow(), isolate))
                {
                    let elements =
                        DirectHandle::<FixedArrayBase>::from_handle(handle::<Tagged<FixedArrayBase>, FixedArrayBase>(
                            JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                            isolate,
                        ));
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let mut switch_to_protocol = false;
                    if Object::to_uint32(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut len)
                        && Object::to_uint32(
                            JSArrayIterator::next_index(array_iterator.arrow().arrow().arrow()).base,
                            &raw mut current_index,
                        )
                    {
                        if !max_count_out.is_null() {
                            *max_count_out = len as usize;
                        }
                        let mut obj_handle = DirectHandle::<Object>::with_object_object(
                            TaggedObject::from_tagged_impl(Smi::zero().base),
                            isolate,
                        );
                        {
                            rt::scoped!(optional_2<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>, no_js = optional_2::<DisallowJavascriptExecution, OptionalMoveBaseDisallowJavascriptExecution>::new());
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                let next_index = current_index.wrapping_add(1);
                                let num = FactoryBase::<Factory>::new_number_from_uint::<
                                    Isolate,
                                    { AllocationType::Young as u8 },
                                >(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>, next_index
                                );
                                JSArrayIterator::set_next_index(
                                    array_iterator.arrow().arrow().arrow(),
                                    num.deref_3(),
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                );
                                if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                                    let smi_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedArray>,
                                        FixedArray,
                                        FixedArrayBase,
                                    >(elements);
                                    let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                        smi_elements.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<FixedArray, Object>,
                                        current_index,
                                    );
                                    if !RuntimeIterableForEachImplClosure_3::call(
                                        &raw const int_visitor,
                                        Smi::to_int(obj),
                                    ) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
                                    let smi_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedArray>,
                                        FixedArray,
                                        FixedArrayBase,
                                    >(elements);
                                    let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                        smi_elements.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<FixedArray, Object>,
                                        current_index,
                                    );
                                    if is_the_hole_object(obj) {
                                        if !RuntimeIterableForEachImplClosure_2::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                                isolate,
                                                RootIndex::UndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !RuntimeIterableForEachImplClosure_3::call(
                                        &raw const int_visitor,
                                        Smi::to_int(obj),
                                    ) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedDoubleArray>,
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                    >(elements);
                                    if !RuntimeIterableForEachImplClosure::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.arrow().arrow().arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedDoubleArray>,
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                    >(elements);
                                    // V8_ENABLE_UNDEFINED_DOUBLE
                                    if FixedDoubleArray::is_the_hole(
                                        double_elements.arrow().arrow().arrow(),
                                        current_index,
                                    ) || FixedDoubleArray::is_undefined(
                                        double_elements.arrow().arrow().arrow(),
                                        current_index,
                                    ) {
                                        if !RuntimeIterableForEachImplClosure_2::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                                isolate,
                                                RootIndex::UndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !RuntimeIterableForEachImplClosure::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.arrow().arrow().arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else {
                                    let fast_elements = casting::cast::<
                                        DirectHandle<FixedArrayBase>,
                                        DirectHandle<FixedArray>,
                                        FixedArray,
                                        FixedArrayBase,
                                    >(elements);
                                    let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                                        fast_elements.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<FixedArray, Object>,
                                        current_index,
                                    );
                                    if is_the_hole_object(obj) {
                                        if !RuntimeIterableForEachImplClosure_2::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::from_handle(Isolate::root_handle(
                                                isolate,
                                                RootIndex::UndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else {
                                        DirectHandle::<Object>::set_value::<TaggedObject>(&raw mut obj_handle, obj);
                                        if !IterableForEachClosureRuntimeIterableForEachImplClosure::call(
                                            &raw const dispatch,
                                            obj_handle,
                                        ) {
                                            break;
                                        }
                                    }
                                }
                                let mut actual_next_index: u32 = 0;
                                // Synchronize back our state from the iterator.
                                if Object::to_uint32(
                                    JSArrayIterator::next_index(array_iterator.arrow().arrow().arrow()).base,
                                    &raw mut actual_next_index,
                                ) {
                                    current_index = actual_next_index.wrapping_sub(1);
                                } else {
                                    switch_to_protocol = true;
                                    break;
                                }
                                if !Object::to_uint32(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut len)
                                {
                                    switch_to_protocol = true;
                                    break;
                                }
                                // Check if all the required invariants still hold.
                                if !is_js_array_iterator(iterator.deref().base)
                                    || Map::prototype(
                                        HeapObject::map(iterator.arrow().arrow().arrow() as *const HeapObject).arrow(),
                                    )
                                    .base
                                    .base
                                    .ne(Context::initial_array_iterator_prototype(
                                        Isolate::native_context(isolate).arrow().arrow() as *const Context,
                                    )
                                    .base
                                    .base)
                                    || !Protectors::is_array_iterator_lookup_chain_intact(isolate)
                                    || !Protectors::is_no_elements_intact(isolate)
                                    || !is_js_array(iterated_object.deref_object())
                                    || (is_holey_elements_kind(kind)
                                        && !JSArray::has_array_prototype(array.arrow().arrow().arrow(), isolate))
                                    || kind
                                        != JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject)
                                    || JSObject::elements(array.arrow().arrow().arrow() as *const JSObject)
                                        .base
                                        .base
                                        .ne(elements.deref().base.base)
                                {
                                    switch_to_protocol = true;
                                    break;
                                }
                                current_index = current_index.wrapping_add(1);
                            }
                        }
                        if switch_to_protocol || current_index < len {
                            if !switch_to_protocol {
                                iterator_close(isolate, iterator);
                                return MaybeDirectHandle::new();
                            }
                            // We had to abandon optimized iteration. Fall through and
                            // continue normal iteration.
                        } else {
                            let num = FactoryBase::<Factory>::new_number_from_uint::<
                                Isolate,
                                { AllocationType::Young as u8 },
                            >(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>, MAX_UINT32
                            );
                            JSArrayIterator::set_next_index(
                                array_iterator.arrow().arrow().arrow(),
                                num.deref_3(),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                            return MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(
                                isolate,
                                RootIndex::UndefinedValue,
                            ));
                        }
                    }
                }
            }
        }
    }
    // Medium fast path for JSSetValueIterator.
    let mut next_method = DirectHandle::<Object>::new();
    assign_return_on_exception!(
        &raw mut next_method,
        Object::get_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(iterator),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::next_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    let mut count: usize = 0;
    let iterator_result_map = DirectHandle::<Map>::with_object(
        Context::iterator_result_map(Isolate::native_context(isolate).arrow().arrow() as *const Context),
        isolate,
    );
    // Create a new handle so we can reuse it.
    let mut next_value_handle =
        DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = iterator_step(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::new();
            }
            // Done
            break;
        }
        let result_obj = result.to_handle_checked();
        if HeapObject::map(result_obj.arrow().arrow().arrow() as *const HeapObject)
            .base
            .base
            .eq(iterator_result_map.deref().base.base)
        {
            let iter_result = casting::cast::<
                DirectHandle<JSReceiver>,
                DirectHandle<JSIteratorResult>,
                JSIteratorResult,
                JSReceiver,
            >(result_obj);
            DirectHandle::<Object>::set_value::<TaggedObject>(
                &raw mut next_value_handle,
                JSIteratorResult::value(iter_result.arrow().arrow().arrow()),
            );
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle::<Object>::new();
            assign_return_on_exception!(
                &raw mut value_handle,
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(result_obj),
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ))
                )
            );
            DirectHandle::<Object>::set_value::<TaggedObject>(&raw mut next_value_handle, value_handle.deref_object());
        }
        if max_count.base.base.base.base.base.has_value() {
            count = count.wrapping_add(1);
            if count > *optional::<usize>::deref_mut(&raw mut max_count) {
                if !max_count_out.is_null() {
                    *max_count_out = count;
                }
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::StackOverflow)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                iterator_close(isolate, iterator);
                return MaybeDirectHandle::new();
            }
        }
        if !IterableForEachClosureRuntimeIterableForEachImplClosure::call(&raw const dispatch, next_value_handle) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            iterator_close(isolate, iterator);
            return MaybeDirectHandle::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out = count;
    }
    MaybeDirectHandle::from_handle::<Object>(Isolate::root_handle(isolate, RootIndex::UndefinedValue))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEachClosure_3<const ALLOW_JS_EXECUTION: bool, IntVisitor, DoubleVisitor, GenericVisitor> {
    pub double_visitor: *mut DoubleVisitor,
    pub generic_visitor: *mut GenericVisitor,
    pub _of: std::marker::PhantomData<IntVisitor>,
}

impl<const ALLOW_JS_EXECUTION: bool, IntVisitor: Copy, DoubleVisitor: Copy, GenericVisitor: Copy>
    IterableForEachClosure_3<ALLOW_JS_EXECUTION, IntVisitor, DoubleVisitor, GenericVisitor>
{
    #[inline]
    pub unsafe fn call(this: *const Self, obj: DirectHandle<Object>) -> bool
    where
        DoubleVisitor: Call,
        GenericVisitor: Call_2,
    {
        if is_smi_object(obj.deref_object()) {
            <DoubleVisitor as Call>::call((*this).double_visitor, Smi::to_int(obj.deref_object()) as f64)
        } else if is_heap_number(obj.deref_object()) {
            <DoubleVisitor as Call>::call(
                (*this).double_visitor,
                Object::number_value_heap_number(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(
                    obj.deref_object(),
                )),
            )
        } else {
            <GenericVisitor as Call_2>::call((*this).generic_visitor, obj)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEachClosure<const ALLOW_JS_EXECUTION: bool, IntVisitor, DoubleVisitor, GenericVisitor> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(IntVisitor, DoubleVisitor, GenericVisitor)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEachClosure_2<const ALLOW_JS_EXECUTION: bool, IntVisitor, DoubleVisitor, GenericVisitor> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(IntVisitor, DoubleVisitor, GenericVisitor)>,
}

impl<const ALLOW_JS_EXECUTION: bool, IntVisitor: Copy, DoubleVisitor: Copy, GenericVisitor: Copy>
    IterableForEachClosure_2<ALLOW_JS_EXECUTION, IntVisitor, DoubleVisitor, GenericVisitor>
{
    #[inline]
    pub unsafe fn call<v_auto: Copy>(this: *const Self, v: v_auto) -> f64
    where
        v_auto: StrictCast_2,
    {
        <v_auto as StrictCast_2>::strict_cast(v)
    }
}

impl<const ALLOW_JS_EXECUTION: bool, IntVisitor: Copy, DoubleVisitor: Copy, GenericVisitor: Copy>
    IterableForEachClosure<ALLOW_JS_EXECUTION, IntVisitor, DoubleVisitor, GenericVisitor>
{
    #[inline]
    pub unsafe fn call_i32(this: *const Self, v: i32) -> i32 { v }

    #[inline]
    pub unsafe fn call<v_auto: Copy>(this: *const Self, v: v_auto) -> i32
    where
        v_auto: StrictCast,
    {
        <v_auto as StrictCast>::strict_cast(v)
    }
}

pub type IterableForEachClosureBuiltinImplMathSumPreciseClosure = IterableForEachClosure_3<
    false,
    BuiltinImplMathSumPreciseClosure_2,
    BuiltinImplMathSumPreciseClosure,
    BuiltinImplMathSumPreciseClosure_3,
>;

pub type IterableForEachClosureRuntimeIterableForEachImplClosure = IterableForEachClosure_3<
    true,
    RuntimeIterableForEachImplClosure_3,
    RuntimeIterableForEachImplClosure,
    RuntimeIterableForEachImplClosure_2,
>;

pub type IterableForEachClosureRuntimeIterableForEachImplClosure_2 = IterableForEachClosure<
    true,
    RuntimeIterableForEachImplClosure_3,
    RuntimeIterableForEachImplClosure,
    RuntimeIterableForEachImplClosure_2,
>;

pub type IterableForEachClosureBuiltinImplMathSumPreciseClosure_2 = IterableForEachClosure<
    false,
    BuiltinImplMathSumPreciseClosure_2,
    BuiltinImplMathSumPreciseClosure,
    BuiltinImplMathSumPreciseClosure_3,
>;

pub type IterableForEachClosureBuiltinImplMathSumPreciseClosure_3 = IterableForEachClosure_2<
    false,
    BuiltinImplMathSumPreciseClosure_2,
    BuiltinImplMathSumPreciseClosure,
    BuiltinImplMathSumPreciseClosure_3,
>;

pub type IterableForEachClosureRuntimeIterableForEachImplClosure_3 = IterableForEachClosure_2<
    true,
    RuntimeIterableForEachImplClosure_3,
    RuntimeIterableForEachImplClosure,
    RuntimeIterableForEachImplClosure_2,
>;
