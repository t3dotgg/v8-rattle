// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-inl.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_DisallowJavascriptExecution_0,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::base::numerics::safe_conversions::{
    strict_cast_f64_f32_f32, strict_cast_f64_f64_f64, strict_cast_f64_u32_u32, strict_cast_i32_i16_i16,
    strict_cast_i32_i8_i8, strict_cast_i32_u16_u16, strict_cast_i32_u8_u8,
};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_math::{
    Builtin_Impl_MathSumPrecise_Lambda_43, Builtin_Impl_MathSumPrecise_Lambda_49, Builtin_Impl_MathSumPrecise_Lambda_55,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{allocation_type, iteration_kind, kMaxUInt32, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Number, HandleScope, handle_Object, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, HOLEY_DOUBLE_ELEMENTS,
    HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsBigIntTypedArrayElementsKind,
    IsFastElementsKind, IsHoleyElementsKind, PACKED_DOUBLE_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS,
    UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsHeapNumber, IsJSArray, IsJSArrayIterator, IsJSFunction, IsJSReceiver, IsJSSetValueIterator,
    IsJSTypedArray_Tagged_HeapObject, IsOrderedHashSet,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_collection::JSSetIterator;
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsHashTableHole, IsNullOrUndefined, IsTheHole, IsUndefined};
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::runtime::runtime_debug::{
    __RT_impl_Runtime_IterableForEach_Lambda_43, __RT_impl_Runtime_IterableForEach_Lambda_52,
    __RT_impl_Runtime_IterableForEach_Lambda_61,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;

/// Helper function to perform IteratorStep in C++.
/// Returns the result object (JSIteratorResult), or undefined if done.
/// https://tc39.es/ecma262/#sec-iteratorstep
#[inline]
pub unsafe fn IteratorStep(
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
    if !Execution::Call(
        isolate,
        next_method,
        DirectHandle::<Object>::new_T_669::<JSReceiver>(iterator),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    )
    .internal_To_T_const_85_50569(&raw mut result)
    {
        return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
    }
    if !IsJSReceiver(result.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_2),
                    message_template::kIteratorResultNotAnObject,
                    result,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
    }
    let result_obj =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(result, SourceLocation::CurrentIfDebug());
    // 2. Let done be Completion(IteratorComplete(result)).
    let done: Tagged_Object =
        if HeapObject::map(result_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(iterator_result_map.internal_op_deref_const_6bcd5().base.base)
        {
            let iter_result = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSIteratorResult>(
                result_obj,
                SourceLocation::CurrentIfDebug(),
            );
            JSIteratorResult::done(iter_result.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        } else {
            let mut done_handle = DirectHandle::<Object>::new();
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(result_obj),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_done_string_15b91(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut done_handle)
            {
                return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
            }
            done_handle.internal_op_deref_const_1a7e3()
        };
    // 5. If done is true, then
    //    a. Set iteratorRecord.[[Done]] to true.
    //    b. Return done.
    if Object::BooleanValue::<Isolate>(done, isolate) {
        return MaybeDirectHandle::<JSReceiver>::new();
    }
    // 6. Return result.
    MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(result_obj)
}

/// https://tc39.es/ecma262/#sec-iteratorclose
#[inline]
pub unsafe fn IteratorClose(isolate: *mut Isolate, iterator: DirectHandle<JSReceiver>) {
    let mut completion_exception = DirectHandle::<Object>::new();
    let mut completion_message = DirectHandle::<Object>::new();
    let has_completion_exception = Isolate::has_exception(isolate);
    if has_completion_exception {
        if Isolate::is_execution_terminating(isolate) {
            // Don't swallow the termination exception.
            return;
        }
        completion_exception =
            DirectHandle::<Object>::internal_new_T_674_f08ef(handle_Object(Isolate::exception(isolate), isolate));
        completion_message =
            DirectHandle::<Object>::internal_new_T_674_f08ef(handle_Object(Isolate::pending_message(isolate), isolate));
        Isolate::clear_exception(isolate);
        Isolate::clear_pending_message(isolate);
    }
    // 3. Let innerResult be GetMethod(iterator, "return").
    let mut return_method = DirectHandle::<Object>::new();
    if Object::GetProperty_Isolate_ptr(isolate, DirectHandle::<JSAny>::new_T_669::<JSReceiver>(iterator), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_return_string_2a925(Isolate::factory(isolate) as *mut FactoryBase<Factory>))).internal_ToHandle_T_const_35_257d1(&raw mut return_method) && !IsNullOrUndefined(return_method.internal_op_deref_const_1a7e3()) {
        // 4. If innerResult.[[Type]] is normal, then
        //   a. Let return be innerResult.[[Value]].
        //   b. If return is undefined, return Completion(completion).
        //   c. Set innerResult to Call(return, iterator).
        let mut inner_result = DirectHandle::<Object>::new();
        if Execution::Call(isolate, return_method, DirectHandle::<Object>::new_T_669::<JSReceiver>(iterator), base_Vector_d161b::<DirectHandle<Object>>::new()).internal_ToHandle_T_const_35_257d1(&raw mut inner_result) {
            // 7. If innerResult.[[Value]] is not an Object, throw a TypeError
            // exception.
            if !has_completion_exception && !IsJSReceiver(inner_result.internal_op_deref_const_1a7e3()) {
                Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(Isolate::factory(isolate), message_template::kCalledOnNonObject, FactoryBase::<Factory>::internal_return_string_2a925(Isolate::factory(isolate) as *mut FactoryBase<Factory>)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
            }
        }
    }
    // 5. If completion is a throw completion, return ? completion.
    // 6. If innerResult is a throw completion, return ? innerResult.
    if has_completion_exception && !Isolate::is_execution_terminating(isolate) {
        Isolate::set_exception(isolate, completion_exception.internal_op_deref_const_1a7e3());
        Isolate::set_pending_message(isolate, completion_message.internal_op_deref_const_1a7e3());
    }
}

#[inline]
pub unsafe fn CloseFreshArrayIterator(
    isolate: *mut Isolate,
    iterated_object: DirectHandle<JSReceiver>,
    next_index: f64,
) {
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        Context::initial_array_iterator_map(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
        ),
        isolate,
    );
    let next_index_obj = DirectHandle_Number::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewNumber::<0>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        next_index,
    ));
    let iterator =
        DirectHandle::<JSArrayIterator>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSArrayIterator,
        >(
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
    JSArrayIterator::set_iterated_object(
        iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        iterated_object.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    JSArrayIterator::set_next_index(
        iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        next_index_obj.internal_op_deref_const_8c205(),
        UPDATE_WRITE_BARRIER,
    );
    JSArrayIterator::set_kind(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(), iteration_kind::kValues);
    IteratorClose(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSArrayIterator>(iterator));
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
pub unsafe fn IterableForEach_0_Lambda_Lambda_Lambda(
    isolate: *mut Isolate,
    items: DirectHandle<Object>,
    int_visitor: Builtin_Impl_MathSumPrecise_Lambda_43,
    mut double_visitor: Builtin_Impl_MathSumPrecise_Lambda_49,
    mut generic_visitor: Builtin_Impl_MathSumPrecise_Lambda_55,
    max_count_out: *mut usize,
    mut max_count: __Cr_optional_15d95<usize>,
) -> MaybeDirectHandle<Object> {
    let dispatch = IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146 {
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
    if IsJSArray(items.internal_op_deref_const_1a7e3()) && Protectors::IsArrayIteratorLookupChainIntact(isolate) {
        let array =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSArray>(items, SourceLocation::CurrentIfDebug());
        let kind =
            JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
        // TODO(olivf): Move this as a helper into ElementsAccessor.
        // Holey arrays are only supported if there are no properties on the lookup
        // chain. This is approximated by checking for the array prototype and
        // ensuring it has not elements.
        if IsFastElementsKind(kind)
            && JSArray::HasArrayPrototype(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
            && (!IsHoleyElementsKind(kind) || Protectors::IsNoElementsIntact(isolate))
        {
            let elements = DirectHandle::<FixedArrayBase>::internal_new_T_Isolate_ptr_439a9(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                isolate,
            );
            let mut len: u32 = 0;
            if Object::ToUint32(
                JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                &raw mut len,
            ) {
                if !max_count_out.is_null() {
                    *max_count_out = len as usize;
                }
                if len == 0 {
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                let mut i: u32 = 0;
                {
                    rt::local!(no_js, DisallowJavascriptExecution);
                    DisallowJavascriptExecution::ctor(no_js);
                    let _no_js = rt::guard(no_js);
                    if kind == PACKED_SMI_ELEMENTS {
                        let smi_elements = internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        );
                        while i < len {
                            let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                smi_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            );
                            if !Builtin_Impl_MathSumPrecise_Lambda_43::call(&raw const int_visitor, Smi::ToInt(obj)) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if kind == HOLEY_SMI_ELEMENTS {
                        let smi_elements = internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        );
                        while i < len {
                            let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                smi_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            );
                            if IsTheHole(obj) {
                                if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                    &raw const generic_visitor,
                                    DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                        isolate,
                                        root_index::kUndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                                &raw const int_visitor,
                                Smi::ToInt(obj),
                            ) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if kind == PACKED_DOUBLE_ELEMENTS {
                        let double_elements = internal_Cast_T_SourceLocation_520_cef79::<
                            FixedArrayBase,
                            FixedDoubleArray,
                        >(elements, SourceLocation::CurrentIfDebug());
                        while i < len {
                            if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                &raw const double_visitor,
                                FixedDoubleArray::get_scalar(
                                    double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    i,
                                ),
                            ) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if kind == HOLEY_DOUBLE_ELEMENTS {
                        let double_elements = internal_Cast_T_SourceLocation_520_cef79::<
                            FixedArrayBase,
                            FixedDoubleArray,
                        >(elements, SourceLocation::CurrentIfDebug());
                        while i < len {
                            // V8_ENABLE_UNDEFINED_DOUBLE
                            if FixedDoubleArray::is_the_hole(
                                double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                i,
                            ) || FixedDoubleArray::is_undefined(
                                double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                i,
                            ) {
                                if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                    &raw const generic_visitor,
                                    DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                        isolate,
                                        root_index::kUndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                &raw const double_visitor,
                                FixedDoubleArray::get_scalar(
                                    double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    i,
                                ),
                            ) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else {
                        let fast_elements = internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                            elements,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let mut obj_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                            isolate,
                        );
                        while i < len {
                            let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                fast_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            );
                            if IsTheHole(obj) {
                                if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                    &raw const generic_visitor,
                                    DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                        isolate,
                                        root_index::kUndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else {
                                DirectHandle::<Object>::SetValue_Tagged_Object(&raw mut obj_handle, obj);
                                if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::internal_call_DirectHandle_Object_const_804e9(&raw const dispatch, obj_handle) {
                                    break;
                                }
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                }
                if i < len {
                    CloseFreshArrayIterator(
                        isolate,
                        DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                        i.wrapping_add(1) as f64,
                    );
                    return MaybeDirectHandle::<Object>::new();
                }
                return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                    isolate,
                    root_index::kUndefinedValue,
                ));
            }
        }
    }
    // Slow path: Iterator protocol.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    if !Object::ToObject_Object_DirectHandle(isolate, items, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle::<Object>::new();
    if !Object::GetMethod(
        isolate,
        receiver,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_289_0bbc7(&raw mut iterator_fn)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && IsJSFunction(iterator_fn.internal_op_deref_const_1a7e3())
    {
        let func = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
            iterator_fn,
            SourceLocation::CurrentIfDebug(),
        );
        if JSFunction::native_context(func.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_eq::<1>(Isolate::native_context(isolate).internal_op_deref_const_a21ff().base.base)
            && Builtins::code(Isolate::builtins(isolate), builtin::TypedArrayPrototypeValues).base.base.SafeEquals_1(
                JSFunction::code(
                    func.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .base
                .base,
            )
        {
            let typed_array = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSTypedArray>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            );
            let kind = JSObject::GetElementsKind(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
            );
            let mut out_of_bounds = false;
            let mut len = JSTypedArray::GetLengthOrOutOfBounds(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw mut out_of_bounds,
            );
            if out_of_bounds
                || JSArrayBufferView::WasDetached(
                    typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                )
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate),
                            message_template::kTypedArrayDetachedErrorOperation,
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                c"iteration".as_ptr(),
                                allocation_type::kYoung,
                            ),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new();
            }
            if !max_count_out.is_null() {
                *max_count_out = len;
            }
            let is_resizable = false;
            match kind {
                UINT8_ELEMENTS | RAB_GSAB_UINT8_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u8>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                INT8_ELEMENTS | RAB_GSAB_INT8_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<i8>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i8>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                UINT16_ELEMENTS | RAB_GSAB_UINT16_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u16>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call_u16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                INT16_ELEMENTS | RAB_GSAB_INT16_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<i16>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call_i16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                UINT32_ELEMENTS | RAB_GSAB_UINT32_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u32>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51::call_u32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                INT32_ELEMENTS | RAB_GSAB_INT32_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<i32>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call_i32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                BIGUINT64_ELEMENTS | RAB_GSAB_BIGUINT64_ELEMENTS => {}
                BIGINT64_ELEMENTS | RAB_GSAB_BIGINT64_ELEMENTS => {}
                UINT8_CLAMPED_ELEMENTS | RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u8>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                FLOAT32_ELEMENTS | RAB_GSAB_FLOAT32_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<f32>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51::call(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                FLOAT64_ELEMENTS | RAB_GSAB_FLOAT64_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<f64>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51::call_f64(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                FLOAT16_ELEMENTS | RAB_GSAB_FLOAT16_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u16>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            fp16_ieee_to_fp32_value(val) as f64,
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                _ => {}
            }
        }
    }
    if IsUndefined(iterator_fn.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSReceiver>(
                    Isolate::factory(isolate_2),
                    message_template::kNotIterable,
                    receiver,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let mut iterator_obj = DirectHandle::<Object>::new();
    if !Execution::Call(
        isolate,
        iterator_fn,
        DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    )
    .internal_To_T_const_85_50569(&raw mut iterator_obj)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    if !IsJSReceiver(iterator_obj.internal_op_deref_const_1a7e3()) {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_3),
                    message_template::kNotAnIterator,
                    iterator_obj,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let iterator =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(iterator_obj, SourceLocation::CurrentIfDebug());
    // Medium fast path for JSArrayIterator.
    if IsJSArrayIterator(iterator.internal_op_deref_const_6bcd5().base)
        && Map::prototype(
            HeapObject::map(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        .base
        .base
        .op_eq::<1>(
            Context::initial_array_iterator_prototype(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )
            .base
            .base,
        )
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && Protectors::IsNoElementsIntact(isolate)
    {
        let array_iterator = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArrayIterator>(
            iterator,
            SourceLocation::CurrentIfDebug(),
        );
        if JSArrayIterator::kind(array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == iteration_kind::kValues
        {
            let iterated_object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    JSArrayIterator::iterated_object(
                        array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base
                    .base,
                ),
                isolate,
            );
            if IsJSArray(iterated_object.internal_op_deref_const_1a7e3()) {
                let array = internal_Cast_T_SourceLocation_520_cef79::<Object, JSArray>(
                    iterated_object,
                    SourceLocation::CurrentIfDebug(),
                );
                let kind = JSObject::GetElementsKind(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                );
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if IsFastElementsKind(kind)
                    && (!IsHoleyElementsKind(kind)
                        || JSArray::HasArrayPrototype(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            isolate,
                        ))
                {
                    let elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(
                        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArrayBase>(
                            JSObject::elements(
                                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                            ),
                            isolate,
                        ),
                    );
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let switch_to_protocol = false;
                    if Object::ToUint32(
                        JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                        &raw mut len,
                    ) && Object::ToUint32(
                        JSArrayIterator::next_index(
                            array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .base,
                        &raw mut current_index,
                    ) {
                        if !max_count_out.is_null() {
                            *max_count_out = len as usize;
                        }
                        let mut obj_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                            isolate,
                        );
                        {
                            let mut no_js = __Cr_optional_695cf::<
                                DisallowJavascriptExecution,
                                __optional_move_base_DisallowJavascriptExecution_0,
                            >::__Cr_new_5e35f();
                            let _no_js_2 = rt::guard(&raw mut no_js);
                            __Cr_optional_695cf::<
                                DisallowJavascriptExecution,
                                __optional_move_base_DisallowJavascriptExecution_0,
                            >::__Cr_emplace_0_467_68d91(&raw mut no_js);
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                if kind == PACKED_SMI_ELEMENTS {
                                    let smi_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                        smi_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                                        &raw const int_visitor,
                                        Smi::ToInt(obj),
                                    ) {
                                        break;
                                    }
                                } else if kind == HOLEY_SMI_ELEMENTS {
                                    let smi_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                        smi_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                                        &raw const int_visitor,
                                        Smi::ToInt(obj),
                                    ) {
                                        break;
                                    }
                                } else if kind == PACKED_DOUBLE_ELEMENTS {
                                    let double_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else if kind == HOLEY_DOUBLE_ELEMENTS {
                                    let double_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    // V8_ENABLE_UNDEFINED_DOUBLE
                                    if FixedDoubleArray::is_the_hole(
                                        double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        current_index,
                                    ) || FixedDoubleArray::is_undefined(
                                        double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        current_index,
                                    ) {
                                        if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else {
                                    let fast_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                        fast_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else {
                                        DirectHandle::<Object>::SetValue_Tagged_Object(&raw mut obj_handle, obj);
                                        if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::internal_call_DirectHandle_Object_const_804e9(&raw const dispatch, obj_handle) {
                                            break;
                                        }
                                    }
                                }
                                current_index = current_index.wrapping_add(1);
                            }
                        }
                        if switch_to_protocol || current_index < len {
                            if !switch_to_protocol {
                                let num = FactoryBase::<Factory>::NewNumberFromUint::<0>(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    current_index.wrapping_add(1),
                                );
                                JSArrayIterator::set_next_index(
                                    array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    num.internal_op_deref_const_fd519(),
                                    UPDATE_WRITE_BARRIER,
                                );
                                IteratorClose(isolate, iterator);
                                return MaybeDirectHandle::<Object>::new();
                            }
                            // We had to abandon optimized iteration. Fall through and
                            // continue normal iteration.
                        } else {
                            let num = FactoryBase::<Factory>::NewNumberFromUint::<0>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                kMaxUInt32,
                            );
                            JSArrayIterator::set_next_index(
                                array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                num.internal_op_deref_const_fd519(),
                                UPDATE_WRITE_BARRIER,
                            );
                            return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                                isolate,
                                root_index::kUndefinedValue,
                            ));
                        }
                    }
                }
            }
        }
    }
    // Medium fast path for JSSetValueIterator.
    if IsJSSetValueIterator(iterator.internal_op_deref_const_6bcd5().base)
        && Map::prototype(
            HeapObject::map(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        .base
        .base
        .op_eq::<1>(
            Context::initial_set_iterator_prototype(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )
            .base
            .base,
        )
        && Protectors::IsSetIteratorLookupChainIntact(isolate)
    {
        let set_iterator = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSSetIterator>(
            iterator,
            SourceLocation::CurrentIfDebug(),
        );
        let table_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            JSCollectionIterator::table(
                set_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollectionIterator
            ),
            isolate,
        );
        if IsOrderedHashSet(table_obj.internal_op_deref_const_1a7e3()) {
            let table = internal_Cast_T_SourceLocation_520_cef79::<Object, OrderedHashSet>(
                table_obj,
                SourceLocation::CurrentIfDebug(),
            );
            if !OrderedHashTable::<OrderedHashSet, 1>::IsObsolete::<{ OrderedHashSet::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut OrderedHashTable<OrderedHashSet, 1>,
            ) {
                let capacity = OrderedHashTable::<OrderedHashSet, 1>::UsedCapacity::<{ OrderedHashSet::kPrefixSize }>(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const OrderedHashTable<OrderedHashSet, 1>,
                );
                if !max_count_out.is_null() {
                    *max_count_out = capacity as usize;
                }
                let mut current_index = Smi::ToInt(JSCollectionIterator::index(
                    set_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollectionIterator,
                ));
                let mut key_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                    isolate,
                );
                {
                    rt::local!(no_js, DisallowJavascriptExecution);
                    DisallowJavascriptExecution::ctor(no_js);
                    let _no_js_3 = rt::guard(no_js);
                    while current_index < capacity {
                        let entry = InternalIndex::new(current_index as usize);
                        let key = OrderedHashTable::<OrderedHashSet, 1>::KeyAt::<
                            { OrderedHashSet::kPrefixSize },
                            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                        >(
                            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *mut OrderedHashTable<OrderedHashSet, 1>,
                            entry,
                        );
                        if !IsHashTableHole(key) {
                            DirectHandle::<Object>::SetValue_Tagged_Object(&raw mut key_handle, key);
                            if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::internal_call_DirectHandle_Object_const_804e9(&raw const dispatch, key_handle) {
                                break;
                            }
                        }
                        current_index = current_index.wrapping_add(1);
                    }
                }
                if current_index < capacity {
                    JSCollectionIterator::set_index(
                        set_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollectionIterator,
                        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(current_index.wrapping_add(1)).base),
                        UPDATE_WRITE_BARRIER,
                    );
                    IteratorClose(isolate, iterator);
                    return MaybeDirectHandle::<Object>::new();
                }
                JSCollectionIterator::set_table(
                    set_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollectionIterator,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_ordered_hash_set().base.base.base,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                    isolate,
                    root_index::kUndefinedValue,
                ));
            }
        }
    }
    let mut next_method = DirectHandle::<Object>::new();
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(iterator),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_next_string_57aa9(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut next_method)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let mut count: usize = 0;
    let iterator_result_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        Context::iterator_result_map(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
        ),
        isolate,
    );
    // Create a new handle so we can reuse it.
    let mut next_value_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        isolate,
    );
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = IteratorStep(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::<Object>::new();
            }
            // Done
            break;
        }
        let result_obj = result.ToHandleChecked();
        if HeapObject::map(result_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(iterator_result_map.internal_op_deref_const_6bcd5().base.base)
        {
            let iter_result = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSIteratorResult>(
                result_obj,
                SourceLocation::CurrentIfDebug(),
            );
            DirectHandle::<Object>::SetValue_Tagged_Object(
                &raw mut next_value_handle,
                JSIteratorResult::value(iter_result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle::<Object>::new();
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(result_obj),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_value_string_cbbd6(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut value_handle)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            DirectHandle::<Object>::SetValue_Tagged_Object(
                &raw mut next_value_handle,
                value_handle.internal_op_deref_const_1a7e3(),
            );
        }
        if max_count.base.base.base.base.base.__Cr_has_value_const_bef97() {
            count = count.wrapping_add(1);
            if count > *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count) {
                if !max_count_out.is_null() {
                    *max_count_out = count;
                }
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kStackOverflow)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                IteratorClose(isolate, iterator);
                return MaybeDirectHandle::<Object>::new();
            }
        }
        if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::internal_call_DirectHandle_Object_const_804e9(
            &raw const dispatch,
            next_value_handle,
        ) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            IteratorClose(isolate, iterator);
            return MaybeDirectHandle::<Object>::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out = count;
    }
    MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(isolate, root_index::kUndefinedValue))
}

pub unsafe fn IterableForEach_1_Lambda_Lambda_Lambda(
    isolate: *mut Isolate,
    items: DirectHandle<Object>,
    int_visitor: __RT_impl_Runtime_IterableForEach_Lambda_43,
    mut double_visitor: __RT_impl_Runtime_IterableForEach_Lambda_52,
    mut generic_visitor: __RT_impl_Runtime_IterableForEach_Lambda_61,
    max_count_out: *mut usize,
    mut max_count: __Cr_optional_15d95<usize>,
) -> MaybeDirectHandle<Object> {
    let dispatch = IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146 {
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
    if !Object::ToObject_Object_DirectHandle(isolate, items, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle::<Object>::new();
    if !Object::GetMethod(
        isolate,
        receiver,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_289_0bbc7(&raw mut iterator_fn)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && IsJSFunction(iterator_fn.internal_op_deref_const_1a7e3())
    {
        let func = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
            iterator_fn,
            SourceLocation::CurrentIfDebug(),
        );
        if JSFunction::native_context(func.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_eq::<1>(Isolate::native_context(isolate).internal_op_deref_const_a21ff().base.base)
            && Builtins::code(Isolate::builtins(isolate), builtin::TypedArrayPrototypeValues).base.base.SafeEquals_1(
                JSFunction::code(
                    func.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .base
                .base,
            )
        {
            let typed_array = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSTypedArray>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            );
            let kind = JSObject::GetElementsKind(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
            );
            let mut out_of_bounds = false;
            let mut len = JSTypedArray::GetLengthOrOutOfBounds(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw mut out_of_bounds,
            );
            if out_of_bounds
                || JSArrayBufferView::WasDetached(
                    typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
                )
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                            Isolate::factory(isolate),
                            message_template::kTypedArrayDetachedErrorOperation,
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                c"iteration".as_ptr(),
                                allocation_type::kYoung,
                            ),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new();
            }
            if !max_count_out.is_null() {
                *max_count_out = len;
            }
            let is_resizable = JSArrayBufferView::IsVariableLength(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView,
            );
            match kind {
                UINT8_ELEMENTS | RAB_GSAB_UINT8_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u8>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                INT8_ELEMENTS | RAB_GSAB_INT8_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<i8>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i8>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                UINT16_ELEMENTS | RAB_GSAB_UINT16_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u16>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call_u16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                INT16_ELEMENTS | RAB_GSAB_INT16_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<i16>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call_i16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                UINT32_ELEMENTS | RAB_GSAB_UINT32_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u32>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd::call_u32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                INT32_ELEMENTS | RAB_GSAB_INT32_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<i32>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call_i32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                BIGUINT64_ELEMENTS | RAB_GSAB_BIGUINT64_ELEMENTS => {}
                BIGINT64_ELEMENTS | RAB_GSAB_BIGINT64_ELEMENTS => {}
                UINT8_CLAMPED_ELEMENTS | RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u8>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                FLOAT32_ELEMENTS | RAB_GSAB_FLOAT32_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<f32>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd::call(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                FLOAT64_ELEMENTS | RAB_GSAB_FLOAT64_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<f64>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd::call_f64(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                FLOAT16_ELEMENTS | RAB_GSAB_FLOAT16_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_b2e93()
                            || i < *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count))
                    {
                        let val = base_ReadUnalignedValue_usize_28_77a81::<u16>(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            fp16_ieee_to_fp32_value(val) as f64,
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle::<Object>::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const JSArrayBufferView,
                            )
                        {
                            Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(Isolate::factory(isolate), message_template::kTypedArrayDetachedErrorOperation, FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"iteration".as_ptr(), allocation_type::kYoung)).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                            return MaybeDirectHandle::<Object>::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                _ => {}
            }
        }
    }
    if IsUndefined(iterator_fn.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSReceiver>(
                    Isolate::factory(isolate_2),
                    message_template::kNotIterable,
                    receiver,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let mut iterator_obj = DirectHandle::<Object>::new();
    if !Execution::Call(
        isolate,
        iterator_fn,
        DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    )
    .internal_To_T_const_85_50569(&raw mut iterator_obj)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    if !IsJSReceiver(iterator_obj.internal_op_deref_const_1a7e3()) {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_3),
                    message_template::kNotAnIterator,
                    iterator_obj,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let iterator =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(iterator_obj, SourceLocation::CurrentIfDebug());
    // Medium fast path for JSArrayIterator.
    if IsJSArrayIterator(iterator.internal_op_deref_const_6bcd5().base)
        && Map::prototype(
            HeapObject::map(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        .base
        .base
        .op_eq::<1>(
            Context::initial_array_iterator_prototype(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )
            .base
            .base,
        )
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && Protectors::IsNoElementsIntact(isolate)
    {
        let array_iterator = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArrayIterator>(
            iterator,
            SourceLocation::CurrentIfDebug(),
        );
        if JSArrayIterator::kind(array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            == iteration_kind::kValues
        {
            let iterated_object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    JSArrayIterator::iterated_object(
                        array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base
                    .base,
                ),
                isolate,
            );
            if IsJSArray(iterated_object.internal_op_deref_const_1a7e3()) {
                let array = internal_Cast_T_SourceLocation_520_cef79::<Object, JSArray>(
                    iterated_object,
                    SourceLocation::CurrentIfDebug(),
                );
                let kind = JSObject::GetElementsKind(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                );
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if IsFastElementsKind(kind)
                    && (!IsHoleyElementsKind(kind)
                        || JSArray::HasArrayPrototype(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            isolate,
                        ))
                {
                    let elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(
                        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArrayBase>(
                            JSObject::elements(
                                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                            ),
                            isolate,
                        ),
                    );
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let mut switch_to_protocol = false;
                    if Object::ToUint32(
                        JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                        &raw mut len,
                    ) && Object::ToUint32(
                        JSArrayIterator::next_index(
                            array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .base,
                        &raw mut current_index,
                    ) {
                        if !max_count_out.is_null() {
                            *max_count_out = len as usize;
                        }
                        let mut obj_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                            isolate,
                        );
                        {
                            let mut no_js = __Cr_optional_695cf::<
                                DisallowJavascriptExecution,
                                __optional_move_base_DisallowJavascriptExecution_0,
                            >::__Cr_new_5e35f();
                            let _no_js = rt::guard(&raw mut no_js);
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                let next_index = current_index.wrapping_add(1);
                                let num = FactoryBase::<Factory>::NewNumberFromUint::<0>(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    next_index,
                                );
                                JSArrayIterator::set_next_index(
                                    array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    num.internal_op_deref_const_fd519(),
                                    UPDATE_WRITE_BARRIER,
                                );
                                if kind == PACKED_SMI_ELEMENTS {
                                    let smi_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                        smi_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                                        &raw const int_visitor,
                                        Smi::ToInt(obj),
                                    ) {
                                        break;
                                    }
                                } else if kind == HOLEY_SMI_ELEMENTS {
                                    let smi_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                        smi_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !__RT_impl_Runtime_IterableForEach_Lambda_61::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                                        &raw const int_visitor,
                                        Smi::ToInt(obj),
                                    ) {
                                        break;
                                    }
                                } else if kind == PACKED_DOUBLE_ELEMENTS {
                                    let double_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else if kind == HOLEY_DOUBLE_ELEMENTS {
                                    let double_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    // V8_ENABLE_UNDEFINED_DOUBLE
                                    if FixedDoubleArray::is_the_hole(
                                        double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        current_index,
                                    ) || FixedDoubleArray::is_undefined(
                                        double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        current_index,
                                    ) {
                                        if !__RT_impl_Runtime_IterableForEach_Lambda_61::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else {
                                    let fast_elements =
                                        internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedArray>(
                                            elements,
                                            SourceLocation::CurrentIfDebug(),
                                        );
                                    let obj = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                        fast_elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !__RT_impl_Runtime_IterableForEach_Lambda_61::call(
                                            &raw const generic_visitor,
                                            DirectHandle::<Object>::internal_new_T_674_f08ef(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else {
                                        DirectHandle::<Object>::SetValue_Tagged_Object(&raw mut obj_handle, obj);
                                        if !IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146::internal_call_DirectHandle_Object_const_bddca(&raw const dispatch, obj_handle) {
                                            break;
                                        }
                                    }
                                }
                                let mut actual_next_index: u32 = 0;
                                // Synchronize back our state from the iterator.
                                if Object::ToUint32(
                                    JSArrayIterator::next_index(
                                        array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    )
                                    .base,
                                    &raw mut actual_next_index,
                                ) {
                                    current_index = actual_next_index.wrapping_sub(1);
                                } else {
                                    switch_to_protocol = true;
                                    break;
                                }
                                if !Object::ToUint32(
                                    JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                                    &raw mut len,
                                ) {
                                    switch_to_protocol = true;
                                    break;
                                }
                                // Check if all the required invariants still hold.
                                if !IsJSArrayIterator(iterator.internal_op_deref_const_6bcd5().base)
                                    || Map::prototype(
                                        HeapObject::map(iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                            as *const HeapObject)
                                        .op_arrow(),
                                    )
                                    .base
                                    .base
                                    .op_ne::<1>(
                                        Context::initial_array_iterator_prototype(
                                            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow()
                                                as *const Context,
                                        )
                                        .base
                                        .base,
                                    )
                                    || !Protectors::IsArrayIteratorLookupChainIntact(isolate)
                                    || !Protectors::IsNoElementsIntact(isolate)
                                    || !IsJSArray(iterated_object.internal_op_deref_const_1a7e3())
                                    || (IsHoleyElementsKind(kind)
                                        && !JSArray::HasArrayPrototype(
                                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            isolate,
                                        ))
                                    || kind
                                        != JSObject::GetElementsKind(
                                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                                as *const JSObject,
                                        )
                                    || JSObject::elements(
                                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                                    )
                                    .base
                                    .base
                                    .op_ne::<1>(elements.internal_op_deref_const_6bcd5().base.base)
                                {
                                    switch_to_protocol = true;
                                    break;
                                }
                                current_index = current_index.wrapping_add(1);
                            }
                        }
                        if switch_to_protocol || current_index < len {
                            if !switch_to_protocol {
                                IteratorClose(isolate, iterator);
                                return MaybeDirectHandle::<Object>::new();
                            }
                            // We had to abandon optimized iteration. Fall through and
                            // continue normal iteration.
                        } else {
                            let num = FactoryBase::<Factory>::NewNumberFromUint::<0>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                kMaxUInt32,
                            );
                            JSArrayIterator::set_next_index(
                                array_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                num.internal_op_deref_const_fd519(),
                                UPDATE_WRITE_BARRIER,
                            );
                            return MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(
                                isolate,
                                root_index::kUndefinedValue,
                            ));
                        }
                    }
                }
            }
        }
    }
    // Medium fast path for JSSetValueIterator.
    let mut next_method = DirectHandle::<Object>::new();
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(iterator),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_next_string_57aa9(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut next_method)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let mut count: usize = 0;
    let iterator_result_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        Context::iterator_result_map(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
        ),
        isolate,
    );
    // Create a new handle so we can reuse it.
    let mut next_value_handle = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        isolate,
    );
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = IteratorStep(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::<Object>::new();
            }
            // Done
            break;
        }
        let result_obj = result.ToHandleChecked();
        if HeapObject::map(result_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(iterator_result_map.internal_op_deref_const_6bcd5().base.base)
        {
            let iter_result = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSIteratorResult>(
                result_obj,
                SourceLocation::CurrentIfDebug(),
            );
            DirectHandle::<Object>::SetValue_Tagged_Object(
                &raw mut next_value_handle,
                JSIteratorResult::value(iter_result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle::<Object>::new();
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(result_obj),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_value_string_cbbd6(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut value_handle)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            DirectHandle::<Object>::SetValue_Tagged_Object(
                &raw mut next_value_handle,
                value_handle.internal_op_deref_const_1a7e3(),
            );
        }
        if max_count.base.base.base.base.base.__Cr_has_value_const_bef97() {
            count = count.wrapping_add(1);
            if count > *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut max_count) {
                if !max_count_out.is_null() {
                    *max_count_out = count;
                }
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kStackOverflow)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                IteratorClose(isolate, iterator);
                return MaybeDirectHandle::<Object>::new();
            }
        }
        if !IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146::internal_call_DirectHandle_Object_const_bddca(
            &raw const dispatch,
            next_value_handle,
        ) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            IteratorClose(isolate, iterator);
            return MaybeDirectHandle::<Object>::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out = count;
    }
    MaybeDirectHandle::<Object>::new_T_263::<Object>(Isolate::root_handle(isolate, root_index::kUndefinedValue))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEach_Lambda_146<const kAllowJSExecution: bool, IntVisitor, DoubleVisitor, GenericVisitor> {
    pub double_visitor: *mut DoubleVisitor,
    pub generic_visitor: *mut GenericVisitor,
    pub _of: std::marker::PhantomData<IntVisitor>,
}

pub type IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146 = IterableForEach_Lambda_146<
    false,
    Builtin_Impl_MathSumPrecise_Lambda_43,
    Builtin_Impl_MathSumPrecise_Lambda_49,
    Builtin_Impl_MathSumPrecise_Lambda_55,
>;

pub type IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146 = IterableForEach_Lambda_146<
    true,
    __RT_impl_Runtime_IterableForEach_Lambda_43,
    __RT_impl_Runtime_IterableForEach_Lambda_52,
    __RT_impl_Runtime_IterableForEach_Lambda_61,
>;

impl IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146 {
    #[inline]
    pub unsafe fn internal_call_DirectHandle_Object_const_804e9(this: *const Self, obj: DirectHandle<Object>) -> bool {
        if IsSmi_Tagged_Object(obj.internal_op_deref_const_1a7e3()) {
            Builtin_Impl_MathSumPrecise_Lambda_49::call(
                (*this).double_visitor,
                Smi::ToInt(obj.internal_op_deref_const_1a7e3()) as f64,
            )
        } else if IsHeapNumber(obj.internal_op_deref_const_1a7e3()) {
            Builtin_Impl_MathSumPrecise_Lambda_49::call(
                (*this).double_visitor,
                Object::NumberValue_Tagged_HeapNumber(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                        obj.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
            )
        } else {
            Builtin_Impl_MathSumPrecise_Lambda_55::call((*this).generic_visitor, obj)
        }
    }
}

impl IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146 {
    #[inline]
    pub unsafe fn internal_call_DirectHandle_Object_const_bddca(this: *const Self, obj: DirectHandle<Object>) -> bool {
        if IsSmi_Tagged_Object(obj.internal_op_deref_const_1a7e3()) {
            __RT_impl_Runtime_IterableForEach_Lambda_52::call(
                (*this).double_visitor,
                Smi::ToInt(obj.internal_op_deref_const_1a7e3()) as f64,
            )
        } else if IsHeapNumber(obj.internal_op_deref_const_1a7e3()) {
            __RT_impl_Runtime_IterableForEach_Lambda_52::call(
                (*this).double_visitor,
                Object::NumberValue_Tagged_HeapNumber(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                        obj.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
            )
        } else {
            __RT_impl_Runtime_IterableForEach_Lambda_61::call((*this).generic_visitor, obj)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_Lambda_343_5621f<
    const kAllowJSExecution: bool,
    IntVisitor,
    DoubleVisitor,
    GenericVisitor,
> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(IntVisitor, DoubleVisitor, GenericVisitor)>,
}

pub type internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f = internal_IterableForEach_Lambda_343_5621f<
    true,
    __RT_impl_Runtime_IterableForEach_Lambda_43,
    __RT_impl_Runtime_IterableForEach_Lambda_52,
    __RT_impl_Runtime_IterableForEach_Lambda_61,
>;

pub type internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b = internal_IterableForEach_Lambda_343_5621f<
    false,
    Builtin_Impl_MathSumPrecise_Lambda_43,
    Builtin_Impl_MathSumPrecise_Lambda_49,
    Builtin_Impl_MathSumPrecise_Lambda_55,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_Lambda_343_ddd07<
    const kAllowJSExecution: bool,
    IntVisitor,
    DoubleVisitor,
    GenericVisitor,
> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(IntVisitor, DoubleVisitor, GenericVisitor)>,
}

pub type internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 = internal_IterableForEach_Lambda_343_ddd07<
    false,
    Builtin_Impl_MathSumPrecise_Lambda_43,
    Builtin_Impl_MathSumPrecise_Lambda_49,
    Builtin_Impl_MathSumPrecise_Lambda_55,
>;

pub type internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd = internal_IterableForEach_Lambda_343_ddd07<
    true,
    __RT_impl_Runtime_IterableForEach_Lambda_43,
    __RT_impl_Runtime_IterableForEach_Lambda_52,
    __RT_impl_Runtime_IterableForEach_Lambda_61,
>;

impl<const kAllowJSExecution: bool, IntVisitor: Copy, DoubleVisitor: Copy, GenericVisitor: Copy>
    internal_IterableForEach_Lambda_343_ddd07<kAllowJSExecution, IntVisitor, DoubleVisitor, GenericVisitor>
{
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> f64 { strict_cast_f64_f64_f64(v) }

    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> f64 { strict_cast_f64_f32_f32(v) }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, v: u32) -> f64 { strict_cast_f64_u32_u32(v) }
}

impl<const kAllowJSExecution: bool, IntVisitor: Copy, DoubleVisitor: Copy, GenericVisitor: Copy>
    internal_IterableForEach_Lambda_343_5621f<kAllowJSExecution, IntVisitor, DoubleVisitor, GenericVisitor>
{
    #[inline]
    pub unsafe fn call_i32(this: *const Self, v: i32) -> i32 { v }

    #[inline]
    pub unsafe fn call_i16(this: *const Self, v: i16) -> i32 { strict_cast_i32_i16_i16(v) }

    #[inline]
    pub unsafe fn call(this: *const Self, v: i8) -> i32 { strict_cast_i32_i8_i8(v) }

    #[inline]
    pub unsafe fn call_u8(this: *const Self, v: u8) -> i32 { strict_cast_i32_u8_u8(v) }

    #[inline]
    pub unsafe fn call_u16(this: *const Self, v: u16) -> i32 { strict_cast_i32_u16_u16(v) }
}
