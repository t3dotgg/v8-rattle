// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-inl.h

use crate::builtin_definitions::builtin;
use crate::lib::optional::{OptionalDisallowJavascriptExecution, optional_2};
use crate::src::base::logging::v8_fatal;
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{AllocationType, IterationKind, MAX_UINT32, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception, assign_return_on_exception_2, assign_return_on_exception_6, throw_new_error,
};
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::casting;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::{
    ElementsKind, is_bigint_typed_array_elements_kind, is_fast_elements_kind, is_holey_elements_kind,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    is_heap_number, is_js_array, is_js_array_iterator, is_js_function, is_js_receiver, is_js_set_value_iterator,
    is_js_typed_array_heap_object, is_ordered_hash_set,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::JSSetIterator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    is_hash_table_hole_object, is_null_or_undefined, is_the_hole_object, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::Number;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use rt::{Place as _, Ptr, Text as _};

/// Helper function to perform IteratorStep in C++.
/// Returns the result object (JSIteratorResult), or undefined if done.
/// https://tc39.es/ecma262/#sec-iteratorstep
#[inline]
pub unsafe fn iterator_step(
    isolate: Ptr<Isolate>,
    iterator: DirectHandle<JSReceiver>,
    next_method: DirectHandle<Object, Handle<Object>>,
    iterator_result_map: DirectHandle<Map>,
) -> MaybeDirectHandle<JSReceiver> {
    // While the iteration with natively supported iterators is very efficient,
    // the following call to the generic next method has unfortunately about 30%
    // overhead over the CSA version in IteratorAssembler.
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    // 1. Let result be ? IteratorNext(iteratorRecord).
    assign_return_on_exception_2!(
        result.p(),
        Execution::call(isolate, next_method, DirectHandle::from_direct_handle_js_receiver(iterator), Vector::new())
    );
    if !is_js_receiver(result.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::IteratorResultNotAnObject, result)
        );
    }
    let result_obj = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(result);
    // 2. Let done be Completion(IteratorComplete(result)).
    let done: TaggedObject = if result_obj.map().base.base.eq(iterator_result_map.deref().base.base) {
        let iter_result = cast::<JSIteratorResult, JSReceiver, _, DirectHandle<JSIteratorResult>>(result_obj);
        iter_result.done()
    } else {
        let mut done_handle = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            done_handle.p(),
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(result_obj),
                DirectHandle::from_handle_internalized_string(isolate.factory().done_string())
            )
        );
        done_handle.deref_object()
    };
    // 5. If done is true, then
    //    a. Set iteratorRecord.[[Done]] to true.
    //    b. Return done.
    if Object::boolean_value(done, isolate) {
        return MaybeDirectHandle::new();
    }
    // 6. Return result.
    MaybeDirectHandle::from_direct_handle(result_obj)
}

/// https://tc39.es/ecma262/#sec-iteratorclose
#[inline]
pub unsafe fn iterator_close(isolate: Ptr<Isolate>, iterator: DirectHandle<JSReceiver>) {
    let mut completion_exception = DirectHandle::<Object, Handle<Object>>::new();
    let mut completion_message = DirectHandle::<Object, Handle<Object>>::new();
    let has_completion_exception = isolate.has_exception();
    if has_completion_exception {
        if isolate.is_execution_terminating() {
            // Don't swallow the termination exception.
            return;
        }
        completion_exception = DirectHandle::<Object, Handle<Object>>::from_handle(handle::<_, Handle<Object>>(
            isolate.exception(),
            isolate,
        ));
        completion_message = DirectHandle::<Object, Handle<Object>>::from_handle(handle::<_, Handle<Object>>(
            isolate.pending_message(),
            isolate,
        ));
        isolate.clear_exception();
        isolate.clear_pending_message();
    }
    // 3. Let innerResult be GetMethod(iterator, "return").
    let mut return_method = DirectHandle::<Object, Handle<Object>>::new();
    if Object::get_property_isolate(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(iterator),
        DirectHandle::from_handle_internalized_string(isolate.factory().return_string()),
    )
    .to_handle_direct_handle_direct_handle_ptr(return_method.p())
        && !is_null_or_undefined(return_method.deref_object())
    {
        // 4. If innerResult.[[Type]] is normal, then
        //   a. Let return be innerResult.[[Value]].
        //   b. If return is undefined, return Completion(completion).
        //   c. Set innerResult to Call(return, iterator).
        let mut inner_result = DirectHandle::<Object, Handle<Object>>::new();
        if Execution::call(
            isolate,
            return_method,
            DirectHandle::from_direct_handle_js_receiver(iterator),
            Vector::new(),
        )
        .to_handle_direct_handle_direct_handle_ptr(inner_result.p())
        {
            // 7. If innerResult.[[Value]] is not an Object, throw a TypeError
            // exception.
            if !has_completion_exception && !is_js_receiver(inner_result.deref_object()) {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_internalized_string(
                                MessageTemplate::CalledOnNonObject,
                                isolate.factory().return_string(),
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
            }
        }
    }
    // 5. If completion is a throw completion, return ? completion.
    // 6. If innerResult is a throw completion, return ? innerResult.
    if has_completion_exception && !isolate.is_execution_terminating() {
        isolate.set_exception(completion_exception.deref_object());
        isolate.set_pending_message(completion_message.deref_object());
    }
}

#[inline]
pub unsafe fn close_fresh_array_iterator(
    isolate: Ptr<Isolate>,
    iterated_object: DirectHandle<JSReceiver>,
    next_index: f64,
) {
    let map = <DirectHandle<Map>>::with_object(isolate.native_context().initial_array_iterator_map(), isolate);
    let next_index_obj =
        DirectHandle::<Number, Handle<Number>>::from_handle(isolate.factory().new_number_young(next_index));
    let iterator =
        <DirectHandle<JSArrayIterator>>::from_handle(cast::<JSArrayIterator, JSObject, _, Handle_2<JSArrayIterator>>(
            isolate.factory().new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
    iterator.set_iterated_object(iterated_object.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    iterator.set_next_index(next_index_obj.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    iterator.set_kind(IterationKind::Values);
    iterator_close(isolate, <DirectHandle<JSReceiver>>::from_direct_handle_js_array_iterator(iterator));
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
    isolate: Ptr<Isolate>,
    items: DirectHandle<Object, Handle<Object>>,
    int_visitor: impl Fn(i32) -> bool + Copy,
    double_visitor: impl Fn(f64) -> bool + Copy,
    generic_visitor: impl Fn(DirectHandle<Object, Handle<Object>>) -> bool + Copy,
    max_count_out: Ptr<usize>,
    max_count: optional_2<usize>,
) -> MaybeDirectHandle<Object> {
    let dispatch = move |obj: DirectHandle<Object, Handle<Object>>| {
        if is_smi_object(obj.deref_object()) {
            double_visitor(Smi::to_int(obj.deref_object()) as f64)
        } else if is_heap_number(obj.deref_object()) {
            double_visitor(Object::number_value_heap_number(casting::cast::<HeapNumber, Object, _, _>(
                obj.deref_object(),
            )))
        } else {
            generic_visitor(obj)
        }
    };
    // TODO(olivf): Support a smaller limit. Needs additional counting in the case
    // of holey arrays and deleted set elements.
    // DCHECK_IMPLIES(max_count, std::numeric_limits<uint32_t>::max() <= *max_count);
    // Fast path for JSArray.
    // This corresponds to an optimized version of
    // CreateListIteratorRecord/IteratorNext for arrays where we know the length
    // and elements layout.
    // This is only used if the callback does not allow JS execution as it does
    // not handle resizing.
    if is_js_array(items.deref_object()) && Protectors::is_array_iterator_lookup_chain_intact(isolate) {
        let array = casting::cast::<JSArray, Object, _, DirectHandle<JSArray>>(items);
        let kind = array.get_elements_kind();
        // TODO(olivf): Move this as a helper into ElementsAccessor.
        // Holey arrays are only supported if there are no properties on the lookup
        // chain. This is approximated by checking for the array prototype and
        // ensuring it has not elements.
        if is_fast_elements_kind(kind)
            && array.has_array_prototype(isolate)
            && (!is_holey_elements_kind(kind) || Protectors::is_no_elements_intact(isolate))
        {
            let elements = <DirectHandle<FixedArrayBase>>::with_object(array.elements(), isolate);
            let mut len: u32 = 0;
            if Object::to_uint32(array.length().base, len.p()) {
                // DCHECK_IMPLIES(max_count, len < *max_count);
                if !max_count_out.is_null() {
                    *max_count_out.m() = len as usize;
                }
                if len == 0 {
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                let mut i: u32 = 0;
                {
                    rt::object!(no_js = DisallowJavascriptExecution::construct());
                    if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                        let smi_elements =
                            casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(elements);
                        while i < len {
                            let obj = smi_elements.get(i);
                            if !int_visitor(Smi::to_int(obj)) {
                                break;
                            }
                            i += 1;
                        }
                    } else if matches!(kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
                        let smi_elements =
                            casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(elements);
                        while i < len {
                            let obj = smi_elements.get(i);
                            if is_the_hole_object(obj) {
                                if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                    isolate.root_handle(RootIndex::UndefinedValue),
                                )) {
                                    break;
                                }
                            } else if !int_visitor(Smi::to_int(obj)) {
                                break;
                            }
                            i += 1;
                        }
                    } else if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                        let double_elements =
                            casting::cast::<FixedDoubleArray, FixedArrayBase, _, DirectHandle<FixedDoubleArray>>(
                                elements,
                            );
                        while i < len {
                            if !double_visitor(double_elements.get_scalar(i)) {
                                break;
                            }
                            i += 1;
                        }
                    } else if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                        let double_elements =
                            casting::cast::<FixedDoubleArray, FixedArrayBase, _, DirectHandle<FixedDoubleArray>>(
                                elements,
                            );
                        while i < len {
                            // V8_ENABLE_UNDEFINED_DOUBLE
                            if double_elements.is_the_hole(i) || double_elements.is_undefined(i) {
                                if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                    isolate.root_handle(RootIndex::UndefinedValue),
                                )) {
                                    break;
                                }
                            } else if !double_visitor(double_elements.get_scalar(i)) {
                                break;
                            }
                            i += 1;
                        }
                    } else {
                        let fast_elements =
                            casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(elements);
                        let obj_handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            TaggedObject::from_tagged_impl(Smi::zero().base),
                            isolate,
                        );
                        while i < len {
                            let obj = fast_elements.get(i);
                            if is_the_hole_object(obj) {
                                if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                    isolate.root_handle(RootIndex::UndefinedValue),
                                )) {
                                    break;
                                }
                            } else {
                                obj_handle.set_value_(obj);
                                if !dispatch(obj_handle) {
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
                        DirectHandle::from_direct_handle_js_array(array),
                        (i + 1) as f64,
                    );
                    return MaybeDirectHandle::new();
                }
                return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
            }
        }
    }
    // Slow path: Iterator protocol.
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_on_exception!(receiver.p(), Object::to_object_object_direct_handle(isolate, items, Ptr::null()));
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_6!(
        iterator_fn.p(),
        Object::get_method(isolate, receiver, DirectHandle::from_handle_symbol(isolate.factory().iterator_symbol()))
    );
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if is_js_typed_array_heap_object(receiver.deref().base)
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && is_js_function(iterator_fn.deref_object())
    {
        let func = casting::cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(iterator_fn);
        if func.native_context().base.base.eq(isolate.native_context().deref().base.base)
            && isolate
                .builtins()
                .code(builtin::TypedArrayPrototypeValues)
                .base
                .base
                .safe_equals(func.code(IsolateForSandbox::from_isolate(isolate)).base.base)
        {
            let typed_array = casting::cast::<JSTypedArray, JSReceiver, _, DirectHandle<JSTypedArray>>(receiver);
            let kind = typed_array.get_elements_kind();
            let mut out_of_bounds = false;
            let mut len = typed_array.get_length_or_out_of_bounds(out_of_bounds.p());
            if out_of_bounds || typed_array.was_detached() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_string_handle(
                                MessageTemplate::TypedArrayDetachedErrorOperation,
                                isolate
                                    .factory()
                                    .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return MaybeDirectHandle::new();
            }
            if !max_count_out.is_null() {
                *max_count_out.m() = len;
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
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u8>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosure::<false> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::INT8_ELEMENTS | ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<i8>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i * size_of::<i8>()),
                        );
                        let cast = IterableForEachClosure::<false> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::UINT16_ELEMENTS | ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u16>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = IterableForEachClosure::<false> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::INT16_ELEMENTS | ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<i16>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = IterableForEachClosure::<false> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::UINT32_ELEMENTS | ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u32>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = IterableForEachClosure_2::<false> { _empty: 0 };
                        if !double_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::INT32_ELEMENTS | ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<i32>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = IterableForEachClosure::<false> { _empty: 0 };
                        if !int_visitor(cast.call_i32(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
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
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u8>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosure::<false> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::FLOAT32_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<f32>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = IterableForEachClosure_2::<false> { _empty: 0 };
                        if !double_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::FLOAT64_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<f64>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = IterableForEachClosure_2::<false> { _empty: 0 };
                        if !double_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::FLOAT16_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u16>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !double_visitor(fp16_ieee_to_fp32_value(val) as f64) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                _ => {}
            }
        }
    }
    if is_undefined_object(iterator_fn.deref_object()) {
        throw_new_error!(isolate, new_type_error_with_args_js_receiver(MessageTemplate::NotIterable, receiver));
    }
    let mut iterator_obj = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_2!(
        iterator_obj.p(),
        Execution::call(isolate, iterator_fn, DirectHandle::from_direct_handle_js_receiver(receiver), Vector::new())
    );
    if !is_js_receiver(iterator_obj.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::NotAnIterator, iterator_obj)
        );
    }
    let iterator = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(iterator_obj);
    // Medium fast path for JSArrayIterator.
    if is_js_array_iterator(iterator.deref().base)
        && iterator.map().prototype().base.base.eq(isolate
            .native_context()
            .initial_array_iterator_prototype()
            .base
            .base)
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && Protectors::is_no_elements_intact(isolate)
    {
        let array_iterator = casting::cast::<JSArrayIterator, JSReceiver, _, DirectHandle<JSArrayIterator>>(iterator);
        if matches!(array_iterator.kind(), IterationKind::Values) {
            let iterated_object = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(array_iterator.iterated_object().base.base),
                isolate,
            );
            if is_js_array(iterated_object.deref_object()) {
                let array = casting::cast::<JSArray, Object, _, DirectHandle<JSArray>>(iterated_object);
                let kind = array.get_elements_kind();
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if is_fast_elements_kind(kind) && (!is_holey_elements_kind(kind) || array.has_array_prototype(isolate))
                {
                    let elements = <DirectHandle<FixedArrayBase>>::from_handle(handle::<_, Handle_2<FixedArrayBase>>(
                        array.elements(),
                        isolate,
                    ));
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let switch_to_protocol = false;
                    if Object::to_uint32(array.length().base, len.p())
                        && Object::to_uint32(array_iterator.next_index().base, current_index.p())
                    {
                        // DCHECK_IMPLIES(max_count, len < *max_count);
                        if !max_count_out.is_null() {
                            *max_count_out.m() = len as usize;
                        }
                        let obj_handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            TaggedObject::from_tagged_impl(Smi::zero().base),
                            isolate,
                        );
                        {
                            rt::scoped!(
                                OptionalDisallowJavascriptExecution,
                                no_js = OptionalDisallowJavascriptExecution::new()
                            );
                            no_js.emplace_0();
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                                    let smi_elements =
                                        casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(
                                            elements,
                                        );
                                    let obj = smi_elements.get(current_index);
                                    if !int_visitor(Smi::to_int(obj)) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
                                    let smi_elements =
                                        casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(
                                            elements,
                                        );
                                    let obj = smi_elements.get(current_index);
                                    if is_the_hole_object(obj) {
                                        if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                            isolate.root_handle(RootIndex::UndefinedValue),
                                        )) {
                                            break;
                                        }
                                    } else if !int_visitor(Smi::to_int(obj)) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                        _,
                                        DirectHandle<FixedDoubleArray>,
                                    >(elements);
                                    if !double_visitor(double_elements.get_scalar(current_index)) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                        _,
                                        DirectHandle<FixedDoubleArray>,
                                    >(elements);
                                    // V8_ENABLE_UNDEFINED_DOUBLE
                                    if double_elements.is_the_hole(current_index)
                                        || double_elements.is_undefined(current_index)
                                    {
                                        if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                            isolate.root_handle(RootIndex::UndefinedValue),
                                        )) {
                                            break;
                                        }
                                    } else if !double_visitor(double_elements.get_scalar(current_index)) {
                                        break;
                                    }
                                } else {
                                    let fast_elements =
                                        casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(
                                            elements,
                                        );
                                    let obj = fast_elements.get(current_index);
                                    if is_the_hole_object(obj) {
                                        if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                            isolate.root_handle(RootIndex::UndefinedValue),
                                        )) {
                                            break;
                                        }
                                    } else {
                                        obj_handle.set_value_(obj);
                                        if !dispatch(obj_handle) {
                                            break;
                                        }
                                    }
                                }
                                current_index = current_index.wrapping_add(1);
                            }
                        }
                        if switch_to_protocol || current_index < len {
                            if !switch_to_protocol {
                                let num = isolate.factory().new_number_from_uint_young(current_index.wrapping_add(1));
                                array_iterator.set_next_index(num.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                                iterator_close(isolate, iterator);
                                return MaybeDirectHandle::new();
                            }
                            // We had to abandon optimized iteration. Fall through and
                            // continue normal iteration.
                        } else {
                            let num = isolate.factory().new_number_from_uint_young(MAX_UINT32);
                            array_iterator.set_next_index(num.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                            return MaybeDirectHandle::from_handle::<Object, _>(
                                isolate.root_handle(RootIndex::UndefinedValue),
                            );
                        }
                    }
                }
            }
        }
    }
    // Medium fast path for JSSetValueIterator.
    if is_js_set_value_iterator(iterator.deref().base)
        && iterator.map().prototype().base.base.eq(isolate.native_context().initial_set_iterator_prototype().base.base)
        && Protectors::is_set_iterator_lookup_chain_intact(isolate)
    {
        let set_iterator = casting::cast::<JSSetIterator, JSReceiver, _, DirectHandle<JSSetIterator>>(iterator);
        let table_obj = DirectHandle::<Object, Handle<Object>>::with_object_object(set_iterator.table(), isolate);
        if is_ordered_hash_set(table_obj.deref_object()) {
            let table = casting::cast::<OrderedHashSet, Object, _, DirectHandle<OrderedHashSet>>(table_obj);
            if !table.is_obsolete::<{ OrderedHashSet::PREFIX_SIZE }>() {
                let capacity = table.used_capacity();
                // DCHECK_IMPLIES(max_count, static_cast<unsigned int>(capacity) < *max_count);
                if !max_count_out.is_null() {
                    *max_count_out.m() = capacity as usize;
                }
                let mut current_index = Smi::to_int(set_iterator.index());
                let key_handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::zero().base),
                    isolate,
                );
                {
                    rt::object!(no_js = DisallowJavascriptExecution::construct());
                    while current_index < capacity {
                        let entry = InternalIndex::new(current_index as usize);
                        let key = table.key_at(entry);
                        if !is_hash_table_hole_object(key) {
                            key_handle.set_value_(key);
                            if !dispatch(key_handle) {
                                break;
                            }
                        }
                        current_index += 1;
                    }
                }
                if current_index < capacity {
                    set_iterator.set_index(
                        TaggedObject::from_tagged_impl(Smi::from_int(current_index + 1).base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    iterator_close(isolate, iterator);
                    return MaybeDirectHandle::new();
                }
                set_iterator.set_table(
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).empty_ordered_hash_set().base.base.base,
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
            }
        }
    }
    let mut next_method = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_2!(
        next_method.p(),
        Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(iterator),
            DirectHandle::from_handle_internalized_string(isolate.factory().next_string())
        )
    );
    let mut count: usize = 0;
    let iterator_result_map = <DirectHandle<Map>>::with_object(isolate.native_context().iterator_result_map(), isolate);
    // Create a new handle so we can reuse it.
    let next_value_handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::zero().base),
        isolate,
    );
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = iterator_step(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if isolate.has_exception() {
                return MaybeDirectHandle::new();
            }
            // Done
            break;
        }
        let result_obj = result.to_handle_checked();
        if result_obj.map().base.base.eq(iterator_result_map.deref().base.base) {
            let iter_result =
                casting::cast::<JSIteratorResult, JSReceiver, _, DirectHandle<JSIteratorResult>>(result_obj);
            next_value_handle.set_value_(iter_result.value());
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle::<Object, Handle<Object>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_2!(
                value_handle.p(),
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(result_obj),
                    DirectHandle::from_handle_internalized_string(isolate.factory().value_string())
                )
            );
            next_value_handle.set_value_(value_handle.deref_object());
        }
        if max_count.has_value() {
            count = count.wrapping_add(1);
            if count > *max_count.deref_mut() {
                if !max_count_out.is_null() {
                    *max_count_out.m() = count;
                }
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate.factory().new_range_error(MessageTemplate::StackOverflow).deref().base.base,
                    ),
                    Ptr::null(),
                    false,
                );
                iterator_close(isolate, iterator);
                return MaybeDirectHandle::new();
            }
        }
        if !dispatch(next_value_handle) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            iterator_close(isolate, iterator);
            return MaybeDirectHandle::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out.m() = count;
    }
    MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue))
}

pub unsafe fn iterable_for_each_allow_js_execution(
    isolate: Ptr<Isolate>,
    items: DirectHandle<Object, Handle<Object>>,
    int_visitor: impl Fn(i32) -> bool + Copy,
    double_visitor: impl Fn(f64) -> bool + Copy,
    generic_visitor: impl Fn(DirectHandle<Object, Handle<Object>>) -> bool + Copy,
    max_count_out: Ptr<usize>,
    max_count: optional_2<usize>,
) -> MaybeDirectHandle<Object> {
    let dispatch = move |obj: DirectHandle<Object, Handle<Object>>| {
        if is_smi_object(obj.deref_object()) {
            double_visitor(Smi::to_int(obj.deref_object()) as f64)
        } else if is_heap_number(obj.deref_object()) {
            double_visitor(Object::number_value_heap_number(casting::cast::<HeapNumber, Object, _, _>(
                obj.deref_object(),
            )))
        } else {
            generic_visitor(obj)
        }
    };
    // TODO(olivf): Support a smaller limit. Needs additional counting in the case
    // of holey arrays and deleted set elements.
    // DCHECK_IMPLIES(max_count, std::numeric_limits<uint32_t>::max() <= *max_count);
    // Fast path for JSArray.
    // This corresponds to an optimized version of
    // CreateListIteratorRecord/IteratorNext for arrays where we know the length
    // and elements layout.
    // This is only used if the callback does not allow JS execution as it does
    // not handle resizing.
    // Slow path: Iterator protocol.
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_on_exception!(receiver.p(), Object::to_object_object_direct_handle(isolate, items, Ptr::null()));
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_6!(
        iterator_fn.p(),
        Object::get_method(isolate, receiver, DirectHandle::from_handle_symbol(isolate.factory().iterator_symbol()))
    );
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if is_js_typed_array_heap_object(receiver.deref().base)
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && is_js_function(iterator_fn.deref_object())
    {
        let func = casting::cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(iterator_fn);
        if func.native_context().base.base.eq(isolate.native_context().deref().base.base)
            && isolate
                .builtins()
                .code(builtin::TypedArrayPrototypeValues)
                .base
                .base
                .safe_equals(func.code(IsolateForSandbox::from_isolate(isolate)).base.base)
        {
            let typed_array = casting::cast::<JSTypedArray, JSReceiver, _, DirectHandle<JSTypedArray>>(receiver);
            let kind = typed_array.get_elements_kind();
            let mut out_of_bounds = false;
            let mut len = typed_array.get_length_or_out_of_bounds(out_of_bounds.p());
            if out_of_bounds || typed_array.was_detached() {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_string_handle(
                                MessageTemplate::TypedArrayDetachedErrorOperation,
                                isolate
                                    .factory()
                                    .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return MaybeDirectHandle::new();
            }
            if !max_count_out.is_null() {
                *max_count_out.m() = len;
            }
            let is_resizable = typed_array.is_variable_length();
            match kind {
                ElementsKind::UINT8_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u8>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosure::<true> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::INT8_ELEMENTS | ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<i8>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i * size_of::<i8>()),
                        );
                        let cast = IterableForEachClosure::<true> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::UINT16_ELEMENTS | ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u16>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = IterableForEachClosure::<true> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::INT16_ELEMENTS | ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<i16>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = IterableForEachClosure::<true> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::UINT32_ELEMENTS | ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u32>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = IterableForEachClosure_2::<true> { _empty: 0 };
                        if !double_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::INT32_ELEMENTS | ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<i32>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = IterableForEachClosure::<true> { _empty: 0 };
                        if !int_visitor(cast.call_i32(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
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
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u8>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i * size_of::<u8>()),
                        );
                        let cast = IterableForEachClosure::<true> { _empty: 0 };
                        if !int_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::FLOAT32_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<f32>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = IterableForEachClosure_2::<true> { _empty: 0 };
                        if !double_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::FLOAT64_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<f64>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = IterableForEachClosure_2::<true> { _empty: 0 };
                        if !double_visitor(cast.call(val)) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                ElementsKind::FLOAT16_ELEMENTS | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                    rt::check!(
                        !is_bigint_typed_array_elements_kind(kind),
                        v8_fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len && (!max_count.to_bool() || i < *max_count.deref_mut()) {
                        let val = read_unaligned_value::<u16>(
                            (typed_array.data_ptr().raw() as usize).wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !double_visitor(fp16_ieee_to_fp32_value(val) as f64) {
                            close_fresh_array_iterator(
                                isolate,
                                DirectHandle::from_direct_handle_js_typed_array(typed_array),
                                (i + 1) as f64,
                            );
                            return MaybeDirectHandle::new();
                        }
                        len =
                            if is_resizable { typed_array.get_length_or_out_of_bounds(out_of_bounds.p()) } else { len };
                        if out_of_bounds || typed_array.was_detached() {
                            isolate.throw(
                                TaggedObject::from_tagged_impl(
                                    isolate
                                        .factory()
                                        .new_type_error_with_args_string_handle(
                                            MessageTemplate::TypedArrayDetachedErrorOperation,
                                            isolate
                                                .factory()
                                                .new_string_from_ascii_checked(c"iteration".p(), AllocationType::Young),
                                        )
                                        .deref()
                                        .base
                                        .base,
                                ),
                                Ptr::null(),
                                false,
                            );
                            return MaybeDirectHandle::new();
                        }
                        i += 1;
                    }
                    return MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue));
                }
                _ => {}
            }
        }
    }
    if is_undefined_object(iterator_fn.deref_object()) {
        throw_new_error!(isolate, new_type_error_with_args_js_receiver(MessageTemplate::NotIterable, receiver));
    }
    let mut iterator_obj = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_2!(
        iterator_obj.p(),
        Execution::call(isolate, iterator_fn, DirectHandle::from_direct_handle_js_receiver(receiver), Vector::new())
    );
    if !is_js_receiver(iterator_obj.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::NotAnIterator, iterator_obj)
        );
    }
    let iterator = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(iterator_obj);
    // Medium fast path for JSArrayIterator.
    if is_js_array_iterator(iterator.deref().base)
        && iterator.map().prototype().base.base.eq(isolate
            .native_context()
            .initial_array_iterator_prototype()
            .base
            .base)
        && Protectors::is_array_iterator_lookup_chain_intact(isolate)
        && Protectors::is_no_elements_intact(isolate)
    {
        let array_iterator = casting::cast::<JSArrayIterator, JSReceiver, _, DirectHandle<JSArrayIterator>>(iterator);
        if matches!(array_iterator.kind(), IterationKind::Values) {
            let iterated_object = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(array_iterator.iterated_object().base.base),
                isolate,
            );
            if is_js_array(iterated_object.deref_object()) {
                let array = casting::cast::<JSArray, Object, _, DirectHandle<JSArray>>(iterated_object);
                let kind = array.get_elements_kind();
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if is_fast_elements_kind(kind) && (!is_holey_elements_kind(kind) || array.has_array_prototype(isolate))
                {
                    let elements = <DirectHandle<FixedArrayBase>>::from_handle(handle::<_, Handle_2<FixedArrayBase>>(
                        array.elements(),
                        isolate,
                    ));
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let mut switch_to_protocol = false;
                    if Object::to_uint32(array.length().base, len.p())
                        && Object::to_uint32(array_iterator.next_index().base, current_index.p())
                    {
                        // DCHECK_IMPLIES(max_count, len < *max_count);
                        if !max_count_out.is_null() {
                            *max_count_out.m() = len as usize;
                        }
                        let obj_handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            TaggedObject::from_tagged_impl(Smi::zero().base),
                            isolate,
                        );
                        {
                            rt::scoped!(
                                OptionalDisallowJavascriptExecution,
                                no_js = OptionalDisallowJavascriptExecution::new()
                            );
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                let next_index = current_index.wrapping_add(1);
                                let num = isolate.factory().new_number_from_uint_young(next_index);
                                array_iterator.set_next_index(num.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                                if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                                    let smi_elements =
                                        casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(
                                            elements,
                                        );
                                    let obj = smi_elements.get(current_index);
                                    if !int_visitor(Smi::to_int(obj)) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_SMI_ELEMENTS) {
                                    let smi_elements =
                                        casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(
                                            elements,
                                        );
                                    let obj = smi_elements.get(current_index);
                                    if is_the_hole_object(obj) {
                                        if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                            isolate.root_handle(RootIndex::UndefinedValue),
                                        )) {
                                            break;
                                        }
                                    } else if !int_visitor(Smi::to_int(obj)) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                        _,
                                        DirectHandle<FixedDoubleArray>,
                                    >(elements);
                                    if !double_visitor(double_elements.get_scalar(current_index)) {
                                        break;
                                    }
                                } else if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                                    let double_elements = casting::cast::<
                                        FixedDoubleArray,
                                        FixedArrayBase,
                                        _,
                                        DirectHandle<FixedDoubleArray>,
                                    >(elements);
                                    // V8_ENABLE_UNDEFINED_DOUBLE
                                    if double_elements.is_the_hole(current_index)
                                        || double_elements.is_undefined(current_index)
                                    {
                                        if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                            isolate.root_handle(RootIndex::UndefinedValue),
                                        )) {
                                            break;
                                        }
                                    } else if !double_visitor(double_elements.get_scalar(current_index)) {
                                        break;
                                    }
                                } else {
                                    let fast_elements =
                                        casting::cast::<FixedArray, FixedArrayBase, _, DirectHandle<FixedArray>>(
                                            elements,
                                        );
                                    let obj = fast_elements.get(current_index);
                                    if is_the_hole_object(obj) {
                                        if !generic_visitor(DirectHandle::<Object, Handle<Object>>::from_handle(
                                            isolate.root_handle(RootIndex::UndefinedValue),
                                        )) {
                                            break;
                                        }
                                    } else {
                                        obj_handle.set_value_(obj);
                                        if !dispatch(obj_handle) {
                                            break;
                                        }
                                    }
                                }
                                let mut actual_next_index: u32 = 0;
                                // Synchronize back our state from the iterator.
                                if Object::to_uint32(array_iterator.next_index().base, actual_next_index.p()) {
                                    current_index = actual_next_index.wrapping_sub(1);
                                } else {
                                    switch_to_protocol = true;
                                    break;
                                }
                                if !Object::to_uint32(array.length().base, len.p()) {
                                    switch_to_protocol = true;
                                    break;
                                }
                                // Check if all the required invariants still hold.
                                if !is_js_array_iterator(iterator.deref().base)
                                    || iterator.map().prototype().base.base.ne(isolate
                                        .native_context()
                                        .initial_array_iterator_prototype()
                                        .base
                                        .base)
                                    || !Protectors::is_array_iterator_lookup_chain_intact(isolate)
                                    || !Protectors::is_no_elements_intact(isolate)
                                    || !is_js_array(iterated_object.deref_object())
                                    || (is_holey_elements_kind(kind) && !array.has_array_prototype(isolate))
                                    || kind != array.get_elements_kind()
                                    || array.elements().base.base.ne(elements.deref().base.base)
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
                            let num = isolate.factory().new_number_from_uint_young(MAX_UINT32);
                            array_iterator.set_next_index(num.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                            return MaybeDirectHandle::from_handle::<Object, _>(
                                isolate.root_handle(RootIndex::UndefinedValue),
                            );
                        }
                    }
                }
            }
        }
    }
    // Medium fast path for JSSetValueIterator.
    let mut next_method = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_2!(
        next_method.p(),
        Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(iterator),
            DirectHandle::from_handle_internalized_string(isolate.factory().next_string())
        )
    );
    let mut count: usize = 0;
    let iterator_result_map = <DirectHandle<Map>>::with_object(isolate.native_context().iterator_result_map(), isolate);
    // Create a new handle so we can reuse it.
    let next_value_handle = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::zero().base),
        isolate,
    );
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = iterator_step(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if isolate.has_exception() {
                return MaybeDirectHandle::new();
            }
            // Done
            break;
        }
        let result_obj = result.to_handle_checked();
        if result_obj.map().base.base.eq(iterator_result_map.deref().base.base) {
            let iter_result =
                casting::cast::<JSIteratorResult, JSReceiver, _, DirectHandle<JSIteratorResult>>(result_obj);
            next_value_handle.set_value_(iter_result.value());
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle::<Object, Handle<Object>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_2!(
                value_handle.p(),
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(result_obj),
                    DirectHandle::from_handle_internalized_string(isolate.factory().value_string())
                )
            );
            next_value_handle.set_value_(value_handle.deref_object());
        }
        if max_count.has_value() {
            count = count.wrapping_add(1);
            if count > *max_count.deref_mut() {
                if !max_count_out.is_null() {
                    *max_count_out.m() = count;
                }
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate.factory().new_range_error(MessageTemplate::StackOverflow).deref().base.base,
                    ),
                    Ptr::null(),
                    false,
                );
                iterator_close(isolate, iterator);
                return MaybeDirectHandle::new();
            }
        }
        if !dispatch(next_value_handle) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            iterator_close(isolate, iterator);
            return MaybeDirectHandle::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out.m() = count;
    }
    MaybeDirectHandle::from_handle::<Object, _>(isolate.root_handle(RootIndex::UndefinedValue))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEachClosure<const ALLOW_JS_EXECUTION: bool> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEachClosure_2<const ALLOW_JS_EXECUTION: bool> {
    pub _empty: u8,
}

impl<const ALLOW_JS_EXECUTION: bool> IterableForEachClosure_2<ALLOW_JS_EXECUTION> {
    #[inline]
    pub unsafe fn call<v_auto: Copy>(&self, v: v_auto) -> f64
    where
        v_auto: StrictCastF64,
    {
        <v_auto as StrictCastF64>::strict_cast(v)
    }
}

impl<const ALLOW_JS_EXECUTION: bool> IterableForEachClosure<ALLOW_JS_EXECUTION> {
    #[inline]
    pub unsafe fn call_i32(&self, v: i32) -> i32 { v }

    #[inline]
    pub unsafe fn call<v_auto: Copy>(&self, v: v_auto) -> i32
    where
        v_auto: StrictCast,
    {
        <v_auto as StrictCast>::strict_cast(v)
    }
}

pub trait StrictCastF64: Sized {
    unsafe fn strict_cast(value: Self) -> f64;
}

pub trait StrictCast: Sized {
    unsafe fn strict_cast(value: Self) -> i32;
}
