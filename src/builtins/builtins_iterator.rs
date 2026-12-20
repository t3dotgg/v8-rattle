// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-inl.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{
    ReadUnalignedValue_f32, ReadUnalignedValue_f64, ReadUnalignedValue_i16, ReadUnalignedValue_i32,
    ReadUnalignedValue_i8, ReadUnalignedValue_u16, ReadUnalignedValue_u32, ReadUnalignedValue_u8,
};
use crate::src::base::numerics::safe_conversions::{
    strict_cast_f64_f32_f32, strict_cast_f64_f64_f64, strict_cast_f64_u32_u32, strict_cast_i32_i16_i16,
    strict_cast_i32_i32_i32, strict_cast_i32_i8_i8, strict_cast_i32_u16_u16, strict_cast_i32_u8_u8,
};
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_math::{
    Builtin_Impl_MathSumPrecise_Lambda_43, Builtin_Impl_MathSumPrecise_Lambda_49, Builtin_Impl_MathSumPrecise_Lambda_55,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{allocation_type, iteration_kind, kMaxUInt32, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::optional_DisallowJavascriptExecution;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::{
    DirectHandle_FixedArrayBase, DirectHandle_JSAny, DirectHandle_JSArrayIterator, DirectHandle_JSReceiver,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_Number, DirectHandle_Object, HandleScope, handle_FixedArrayBase,
    handle_Object,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Object, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_FixedArray_ec10, Cast_FixedDoubleArray_f578, Cast_HeapNumber_Object_Tagged,
    Cast_JSArrayIterator_JSObject_Handle, Cast_JSArrayIterator_af93, Cast_JSArray_Object_DirectHandle,
    Cast_JSFunction_Object_DirectHandle, Cast_JSIteratorResult_dd43, Cast_JSReceiver_Object_DirectHandle,
    Cast_JSSetIterator_f152, Cast_JSTypedArray_a076, Cast_OrderedHashSet_8036,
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
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_object::{
    HeapObject, IsHeapNumber, IsJSArray, IsJSArrayIterator, IsJSFunction, IsJSReceiver, IsJSSetValueIterator,
    IsJSTypedArray_Tagged_HeapObject, IsOrderedHashSet,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSIteratorResult, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsHashTableHole, IsNullOrUndefined, IsTheHole, IsUndefined};
use crate::src::objects::ordered_hash_table::OrderedHashTable_OrderedHashSet_1;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::runtime::runtime_debug::{
    __RT_impl_Runtime_IterableForEach_Lambda_43, __RT_impl_Runtime_IterableForEach_Lambda_52,
    __RT_impl_Runtime_IterableForEach_Lambda_61,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;

// Helper function to perform IteratorStep in C++.
// Returns the result object (JSIteratorResult), or undefined if done.
// https://tc39.es/ecma262/#sec-iteratorstep
#[inline]
pub unsafe fn IteratorStep(
    isolate: *mut Isolate,
    iterator: DirectHandle_JSReceiver,
    next_method: DirectHandle_Object,
    iterator_result_map: DirectHandle_Map,
) -> MaybeDirectHandle_JSReceiver {
    // While the iteration with natively supported iterators is very efficient,
    // the following call to the generic next method has unfortunately about 30%
    // overhead over the CSA version in IteratorAssembler.
    let mut result = DirectHandle_Object::new();
    if !Execution::Call(
        isolate,
        next_method,
        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(iterator),
        Vector_const_DirectHandle_Object::new(),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut result)
    {
        return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
    }
    if !IsJSReceiver(result.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate__),
                    message_template::kIteratorResultNotAnObject,
                    result,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
    }
    let result_obj = Cast_JSReceiver_Object_DirectHandle(result, SourceLocation::CurrentIfDebug());
    let mut done = Tagged_Object::new();
    // 2. Let done be Completion(IteratorComplete(result)).
    if HeapObject::map(result_obj.op_arrow().op_arrow().op_arrow() as *const HeapObject)
        .base
        .base
        .op_eq_1_usize(iterator_result_map.op_deref().base.base)
    {
        let iter_result = Cast_JSIteratorResult_dd43(result_obj, SourceLocation::CurrentIfDebug());
        done = JSIteratorResult::done(iter_result.op_arrow().op_arrow().op_arrow());
    } else {
        let mut done_handle = DirectHandle_Object::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(result_obj),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::done_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut done_handle)
        {
            return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
        }
        done = done_handle.op_deref();
    }
    // 5. If done is true, then
    //    a. Set iteratorRecord.[[Done]] to true.
    //    b. Return done.
    if Object::BooleanValue_Isolate(done, isolate) {
        return MaybeDirectHandle_JSReceiver::new();
    }
    // 6. Return result.
    MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(result_obj)
}

// https://tc39.es/ecma262/#sec-iteratorclose
#[inline]
pub unsafe fn IteratorClose(isolate: *mut Isolate, iterator: DirectHandle_JSReceiver) {
    let mut completion_exception = DirectHandle_Object::new();
    let mut completion_message = DirectHandle_Object::new();
    let has_completion_exception = Isolate::has_exception(isolate);
    if has_completion_exception {
        if Isolate::is_execution_terminating(isolate) {
            // Don't swallow the termination exception.
            return;
        }
        completion_exception = DirectHandle_Object::new_Object(handle_Object(Isolate::exception(isolate), isolate));
        completion_message = DirectHandle_Object::new_Object(handle_Object(Isolate::pending_message(isolate), isolate));
        Isolate::clear_exception(isolate);
        Isolate::clear_pending_message(isolate);
    }
    // 3. Let innerResult be GetMethod(iterator, "return").
    let mut return_method = DirectHandle_Object::new();
    if Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(iterator),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::return_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .ToHandle_Object_DirectHandle_Object_ptr(&raw mut return_method)
        && !IsNullOrUndefined(return_method.op_deref())
    {
        // 4. If innerResult.[[Type]] is normal, then
        //   a. Let return be innerResult.[[Value]].
        //   b. If return is undefined, return Completion(completion).
        //   c. Set innerResult to Call(return, iterator).
        let mut inner_result = DirectHandle_Object::new();
        if Execution::Call(
            isolate,
            return_method,
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(iterator),
            Vector_const_DirectHandle_Object::new(),
        )
        .ToHandle_Object_DirectHandle_Object_ptr(&raw mut inner_result)
        {
            // 7. If innerResult.[[Value]] is not an Object, throw a TypeError
            // exception.
            if !has_completion_exception && !IsJSReceiver(inner_result.op_deref()) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_InternalizedString(
                            Isolate::factory(isolate),
                            message_template::kCalledOnNonObject,
                            FactoryBase_Factory::return_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                        )
                        .op_deref()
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
        Isolate::set_exception(isolate, completion_exception.op_deref());
        Isolate::set_pending_message(isolate, completion_message.op_deref());
    }
}

#[inline]
pub unsafe fn CloseFreshArrayIterator(
    isolate: *mut Isolate,
    iterated_object: DirectHandle_JSReceiver,
    next_index: f64,
) {
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        Context::initial_array_iterator_map(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    let next_index_obj = DirectHandle_Number::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        next_index,
    ));
    let iterator = DirectHandle_JSArrayIterator::new_JSArrayIterator(Cast_JSArrayIterator_JSObject_Handle(
        Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    JSArrayIterator::set_iterated_object(
        iterator.op_arrow().op_arrow().op_arrow(),
        iterated_object.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    JSArrayIterator::set_next_index(
        iterator.op_arrow().op_arrow().op_arrow(),
        next_index_obj.op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    JSArrayIterator::set_kind(iterator.op_arrow().op_arrow().op_arrow(), iteration_kind::kValues);
    IteratorClose(isolate, DirectHandle_JSReceiver::new_JSArrayIterator(iterator));
}

pub unsafe fn IterableForEach_0_Lambda_Lambda_Lambda(
    isolate: *mut Isolate,
    items: DirectHandle_Object,
    int_visitor: Builtin_Impl_MathSumPrecise_Lambda_43,
    mut double_visitor: Builtin_Impl_MathSumPrecise_Lambda_49,
    mut generic_visitor: Builtin_Impl_MathSumPrecise_Lambda_55,
    max_count_out: *mut usize,
    mut max_count: optional_usize,
) -> MaybeDirectHandle_Object {
    let dispatch = IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146 {
        double_visitor: &raw mut double_visitor,
        generic_visitor: &raw mut generic_visitor,
    };
    // Fast path for JSArray.
    // This corresponds to an optimized version of
    // CreateListIteratorRecord/IteratorNext for arrays where we know the length
    // and elements layout.
    // This is only used if the callback does not allow JS execution as it does
    // not handle resizing.
    if IsJSArray(items.op_deref()) && Protectors::IsArrayIteratorLookupChainIntact(isolate) {
        let array = Cast_JSArray_Object_DirectHandle(items, SourceLocation::CurrentIfDebug());
        let kind = JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
        // TODO(olivf): Move this as a helper into ElementsAccessor.
        // Holey arrays are only supported if there are no properties on the lookup
        // chain. This is approximated by checking for the array prototype and
        // ensuring it has not elements.
        if IsFastElementsKind(kind)
            && JSArray::HasArrayPrototype(array.op_arrow().op_arrow().op_arrow(), isolate)
            && (!IsHoleyElementsKind(kind) || Protectors::IsNoElementsIntact(isolate))
        {
            let elements = DirectHandle_FixedArrayBase::new_Tagged_FixedArrayBase(
                JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                isolate,
            );
            let mut len: u32 = 0;
            if Object::ToUint32(JSArray::length(array.op_arrow().op_arrow().op_arrow()).base, &raw mut len) {
                if !max_count_out.is_null() {
                    *max_count_out = len as usize;
                }
                if len == 0 {
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                let mut i: u32 = 0;
                {
                    let mut no_js = rt::room!(DisallowJavascriptExecution);
                    DisallowJavascriptExecution::ctor(&raw mut no_js);
                    let _no_js = rt::guard(&raw mut no_js);
                    if kind == PACKED_SMI_ELEMENTS {
                        let smi_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                        while i < len {
                            let obj = TaggedArrayBase_FixedArray_Object::get(
                                smi_elements.op_arrow().op_arrow().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            );
                            if !Builtin_Impl_MathSumPrecise_Lambda_43::call(&raw const int_visitor, Smi::ToInt(obj)) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if kind == HOLEY_SMI_ELEMENTS {
                        let smi_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                        while i < len {
                            let obj = TaggedArrayBase_FixedArray_Object::get(
                                smi_elements.op_arrow().op_arrow().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            );
                            if IsTheHole(obj) {
                                if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                    &raw const generic_visitor,
                                    DirectHandle_Object::new_Object(Isolate::root_handle(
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
                        let double_elements = Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
                        while i < len {
                            if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                &raw const double_visitor,
                                FixedDoubleArray::get_scalar(double_elements.op_arrow().op_arrow().op_arrow(), i),
                            ) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if kind == HOLEY_DOUBLE_ELEMENTS {
                        let double_elements = Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
                        while i < len {
                            if FixedDoubleArray::is_the_hole(double_elements.op_arrow().op_arrow().op_arrow(), i)
                                || FixedDoubleArray::is_undefined(double_elements.op_arrow().op_arrow().op_arrow(), i)
                            {
                                if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                    &raw const generic_visitor,
                                    DirectHandle_Object::new_Object(Isolate::root_handle(
                                        isolate,
                                        root_index::kUndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                &raw const double_visitor,
                                FixedDoubleArray::get_scalar(double_elements.op_arrow().op_arrow().op_arrow(), i),
                            ) {
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else {
                        let fast_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                        let mut obj_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                            isolate,
                        );
                        while i < len {
                            let obj = TaggedArrayBase_FixedArray_Object::get(
                                fast_elements.op_arrow().op_arrow().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            );
                            if IsTheHole(obj) {
                                if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                    &raw const generic_visitor,
                                    DirectHandle_Object::new_Object(Isolate::root_handle(
                                        isolate,
                                        root_index::kUndefinedValue,
                                    )),
                                ) {
                                    break;
                                }
                            } else {
                                DirectHandle_Object::SetValue(&raw mut obj_handle, obj);
                                if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::call(
                                    &raw const dispatch,
                                    obj_handle,
                                ) {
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
                        DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                        i.wrapping_add(1) as f64,
                    );
                    return MaybeDirectHandle_Object::new();
                }
                return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
                    isolate,
                    root_index::kUndefinedValue,
                ));
            }
        }
    }
    // Slow path: Iterator protocol.
    let mut receiver = DirectHandle_JSReceiver::new();
    if !Object::ToObject_Object_DirectHandle(isolate, items, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle_Object::new();
    if !Object::GetMethod(
        isolate,
        receiver,
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::iterator_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut iterator_fn)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if IsJSTypedArray_Tagged_HeapObject(receiver.op_deref().base)
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && IsJSFunction(iterator_fn.op_deref())
    {
        let func = Cast_JSFunction_Object_DirectHandle(iterator_fn, SourceLocation::CurrentIfDebug());
        if JSFunction::native_context(func.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_eq_1_usize(Isolate::native_context(isolate).op_deref().base.base)
            && Builtins::code(Isolate::builtins(isolate), builtin::TypedArrayPrototypeValues).base.base.SafeEquals_1(
                JSFunction::code(func.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                    .base
                    .base,
            )
        {
            let typed_array = Cast_JSTypedArray_a076(receiver, SourceLocation::CurrentIfDebug());
            let kind =
                JSObject::GetElementsKind(&raw const (*typed_array.op_arrow().op_arrow().op_arrow()).base.base.base);
            let mut out_of_bounds: bool = false;
            let mut len = JSTypedArray::GetLengthOrOutOfBounds(
                typed_array.op_arrow().op_arrow().op_arrow(),
                &raw mut out_of_bounds,
            );
            if out_of_bounds
                || JSArrayBufferView::WasDetached(
                    typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                )
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate),
                            message_template::kTypedArrayDetachedErrorOperation,
                            FactoryBase_Factory::NewStringFromAsciiChecked(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                c"iteration".as_ptr(),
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
                return MaybeDirectHandle_Object::new();
            }
            if !max_count_out.is_null() {
                *max_count_out = len;
            }
            let is_resizable: bool = false;
            match kind {
                UINT8_ELEMENTS | RAB_GSAB_UINT8_ELEMENTS => {
                    rt::check!(
                        !IsBigIntTypedArrayElementsKind(kind),
                        V8_Fatal,
                        c"!IsBigIntTypedArrayElementsKind(kind)"
                    );
                    let mut i: usize = 0;
                    while i < len
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u8(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f6575 { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f6575::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_i8(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i8>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f4e9a { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f4e9a::call_i8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u16(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_2527b { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_2527b::call_u16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_i16(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b::call_i16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u32(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51::call_u32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_i32(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_9e5c5 { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_9e5c5::call_i32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u8(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f0bb7 { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f0bb7::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_f32(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_ca44d { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_ca44d::call_f32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_f64(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_29352 { _empty: 0 };
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_29352::call_f64(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u16(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                            &raw const double_visitor,
                            fp16_ieee_to_fp32_value(val) as f64,
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                _ => {}
            }
        }
    }
    if IsUndefined(iterator_fn.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_JSReceiver(
                    Isolate::factory(isolate__),
                    message_template::kNotIterable,
                    receiver,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut iterator_obj = DirectHandle_Object::new();
    if !Execution::Call(
        isolate,
        iterator_fn,
        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        Vector_const_DirectHandle_Object::new(),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut iterator_obj)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    if !IsJSReceiver(iterator_obj.op_deref()) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kNotAnIterator,
                    iterator_obj,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let iterator = Cast_JSReceiver_Object_DirectHandle(iterator_obj, SourceLocation::CurrentIfDebug());
    // Medium fast path for JSArrayIterator.
    if IsJSArrayIterator(iterator.op_deref().base)
        && Map::prototype(HeapObject::map(iterator.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow())
            .base
            .base
            .op_eq_1_usize(
                Context::initial_array_iterator_prototype(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                )
                .base
                .base,
            )
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && Protectors::IsNoElementsIntact(isolate)
    {
        let array_iterator = Cast_JSArrayIterator_af93(iterator, SourceLocation::CurrentIfDebug());
        if JSArrayIterator::kind(array_iterator.op_arrow().op_arrow().op_arrow()) == iteration_kind::kValues {
            let iterated_object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    JSArrayIterator::iterated_object(array_iterator.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                isolate,
            );
            if IsJSArray(iterated_object.op_deref()) {
                let array = Cast_JSArray_Object_DirectHandle(iterated_object, SourceLocation::CurrentIfDebug());
                let kind = JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if IsFastElementsKind(kind)
                    && (!IsHoleyElementsKind(kind)
                        || JSArray::HasArrayPrototype(array.op_arrow().op_arrow().op_arrow(), isolate))
                {
                    let elements = DirectHandle_FixedArrayBase::new_FixedArrayBase(handle_FixedArrayBase(
                        JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                        isolate,
                    ));
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let switch_to_protocol: bool = false;
                    if Object::ToUint32(JSArray::length(array.op_arrow().op_arrow().op_arrow()).base, &raw mut len)
                        && Object::ToUint32(
                            JSArrayIterator::next_index(array_iterator.op_arrow().op_arrow().op_arrow()).base,
                            &raw mut current_index,
                        )
                    {
                        if !max_count_out.is_null() {
                            *max_count_out = len as usize;
                        }
                        let mut obj_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                            isolate,
                        );
                        {
                            let mut no_js = optional_DisallowJavascriptExecution::new();
                            let _no_js_2 = rt::guard(&raw mut no_js);
                            optional_DisallowJavascriptExecution::emplace_0(&raw mut no_js);
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                if kind == PACKED_SMI_ELEMENTS {
                                    let smi_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                                    let obj = TaggedArrayBase_FixedArray_Object::get(
                                        smi_elements.op_arrow().op_arrow().op_arrow()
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
                                    let smi_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                                    let obj = TaggedArrayBase_FixedArray_Object::get(
                                        smi_elements.op_arrow().op_arrow().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                            &raw const generic_visitor,
                                            DirectHandle_Object::new_Object(Isolate::root_handle(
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
                                        Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
                                    if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().op_arrow().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else if kind == HOLEY_DOUBLE_ELEMENTS {
                                    let double_elements =
                                        Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
                                    if FixedDoubleArray::is_the_hole(
                                        double_elements.op_arrow().op_arrow().op_arrow(),
                                        current_index,
                                    ) || FixedDoubleArray::is_undefined(
                                        double_elements.op_arrow().op_arrow().op_arrow(),
                                        current_index,
                                    ) {
                                        if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                            &raw const generic_visitor,
                                            DirectHandle_Object::new_Object(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !Builtin_Impl_MathSumPrecise_Lambda_49::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().op_arrow().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else {
                                    let fast_elements =
                                        Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                                    let obj = TaggedArrayBase_FixedArray_Object::get(
                                        fast_elements.op_arrow().op_arrow().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !Builtin_Impl_MathSumPrecise_Lambda_55::call(
                                            &raw const generic_visitor,
                                            DirectHandle_Object::new_Object(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else {
                                        DirectHandle_Object::SetValue(&raw mut obj_handle, obj);
                                        if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::call(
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
                                let num = FactoryBase_Factory::NewNumberFromUint_0(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                    current_index.wrapping_add(1),
                                );
                                JSArrayIterator::set_next_index(
                                    array_iterator.op_arrow().op_arrow().op_arrow(),
                                    num.op_deref(),
                                    UPDATE_WRITE_BARRIER,
                                );
                                IteratorClose(isolate, iterator);
                                return MaybeDirectHandle_Object::new();
                            }
                        } else {
                            let num = FactoryBase_Factory::NewNumberFromUint_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                kMaxUInt32,
                            );
                            JSArrayIterator::set_next_index(
                                array_iterator.op_arrow().op_arrow().op_arrow(),
                                num.op_deref(),
                                UPDATE_WRITE_BARRIER,
                            );
                            return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
    if IsJSSetValueIterator(iterator.op_deref().base)
        && Map::prototype(HeapObject::map(iterator.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow())
            .base
            .base
            .op_eq_1_usize(
                Context::initial_set_iterator_prototype(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                )
                .base
                .base,
            )
        && Protectors::IsSetIteratorLookupChainIntact(isolate)
    {
        let set_iterator = Cast_JSSetIterator_f152(iterator, SourceLocation::CurrentIfDebug());
        let table_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            JSCollectionIterator::table(&raw const (*set_iterator.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        if IsOrderedHashSet(table_obj.op_deref()) {
            let table = Cast_OrderedHashSet_8036(table_obj, SourceLocation::CurrentIfDebug());
            if !OrderedHashTable_OrderedHashSet_1::IsObsolete(
                table.op_arrow().op_arrow().op_arrow() as *mut OrderedHashTable_OrderedHashSet_1
            ) {
                let capacity = OrderedHashTable_OrderedHashSet_1::UsedCapacity(
                    table.op_arrow().op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
                );
                if !max_count_out.is_null() {
                    *max_count_out = capacity as usize;
                }
                let mut current_index = Smi::ToInt(JSCollectionIterator::index(
                    &raw const (*set_iterator.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                let mut key_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                    isolate,
                );
                {
                    let mut no_js = rt::room!(DisallowJavascriptExecution);
                    DisallowJavascriptExecution::ctor(&raw mut no_js);
                    let _no_js_3 = rt::guard(&raw mut no_js);
                    while current_index < capacity {
                        let entry = InternalIndex::new(current_index as usize);
                        let key = OrderedHashTable_OrderedHashSet_1::KeyAt(
                            table.op_arrow().op_arrow().op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                            entry,
                        );
                        if !IsHashTableHole(key) {
                            DirectHandle_Object::SetValue(&raw mut key_handle, key);
                            if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::call(&raw const dispatch, key_handle)
                            {
                                break;
                            }
                        }
                        current_index = current_index.wrapping_add(1);
                    }
                }
                if current_index < capacity {
                    JSCollectionIterator::set_index(
                        &raw mut (*set_iterator.op_arrow().op_arrow().op_arrow()).base.base,
                        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(current_index.wrapping_add(1)).base),
                        UPDATE_WRITE_BARRIER,
                    );
                    IteratorClose(isolate, iterator);
                    return MaybeDirectHandle_Object::new();
                }
                JSCollectionIterator::set_table(
                    &raw mut (*set_iterator.op_arrow().op_arrow().op_arrow()).base.base,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_ordered_hash_set().base.base.base,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
                    isolate,
                    root_index::kUndefinedValue,
                ));
            }
        }
    }
    let mut next_method = DirectHandle_Object::new();
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(iterator),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::next_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut next_method)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut count: usize = 0;
    let iterator_result_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        Context::iterator_result_map(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    // Create a new handle so we can reuse it.
    let mut next_value_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        isolate,
    );
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = IteratorStep(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle_Object::new();
            }
            break;
        }
        let result_obj: DirectHandle_JSReceiver = result.ToHandleChecked();
        if HeapObject::map(result_obj.op_arrow().op_arrow().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq_1_usize(iterator_result_map.op_deref().base.base)
        {
            let iter_result = Cast_JSIteratorResult_dd43(result_obj, SourceLocation::CurrentIfDebug());
            DirectHandle_Object::SetValue(
                &raw mut next_value_handle,
                JSIteratorResult::value(iter_result.op_arrow().op_arrow().op_arrow()),
            );
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle_Object::new();
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(result_obj),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut value_handle)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            DirectHandle_Object::SetValue(&raw mut next_value_handle, value_handle.op_deref());
        }
        if max_count.base.base.base.base.base.__Cr_has_value_const_914d6() {
            count = count.wrapping_add(1);
            if count > *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count) {
                if !max_count_out.is_null() {
                    *max_count_out = count;
                }
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kStackOverflow)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                IteratorClose(isolate, iterator);
                return MaybeDirectHandle_Object::new();
            }
        }
        if !IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146::call(&raw const dispatch, next_value_handle) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            IteratorClose(isolate, iterator);
            return MaybeDirectHandle_Object::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out = count;
    }
    MaybeDirectHandle_Object::new_Object(Isolate::root_handle(isolate, root_index::kUndefinedValue))
}

pub unsafe fn IterableForEach_1_Lambda_Lambda_Lambda(
    isolate: *mut Isolate,
    items: DirectHandle_Object,
    int_visitor: __RT_impl_Runtime_IterableForEach_Lambda_43,
    mut double_visitor: __RT_impl_Runtime_IterableForEach_Lambda_52,
    mut generic_visitor: __RT_impl_Runtime_IterableForEach_Lambda_61,
    max_count_out: *mut usize,
    mut max_count: optional_usize,
) -> MaybeDirectHandle_Object {
    let dispatch = IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146 {
        double_visitor: &raw mut double_visitor,
        generic_visitor: &raw mut generic_visitor,
    };
    // Fast path for JSArray.
    // This corresponds to an optimized version of
    // CreateListIteratorRecord/IteratorNext for arrays where we know the length
    // and elements layout.
    // This is only used if the callback does not allow JS execution as it does
    // not handle resizing.
    // Slow path: Iterator protocol.
    let mut receiver = DirectHandle_JSReceiver::new();
    if !Object::ToObject_Object_DirectHandle(isolate, items, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // https://tc39.es/ecma262/#sec-getiterator
    let mut iterator_fn = DirectHandle_Object::new();
    if !Object::GetMethod(
        isolate,
        receiver,
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::iterator_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut iterator_fn)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // Fast path for JSTypedArray.
    // This can be used even if the callback executes JS since it can handle
    // resizing and detaching as typed arrays are not sparse.
    if IsJSTypedArray_Tagged_HeapObject(receiver.op_deref().base)
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && IsJSFunction(iterator_fn.op_deref())
    {
        let func = Cast_JSFunction_Object_DirectHandle(iterator_fn, SourceLocation::CurrentIfDebug());
        if JSFunction::native_context(func.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_eq_1_usize(Isolate::native_context(isolate).op_deref().base.base)
            && Builtins::code(Isolate::builtins(isolate), builtin::TypedArrayPrototypeValues).base.base.SafeEquals_1(
                JSFunction::code(func.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                    .base
                    .base,
            )
        {
            let typed_array = Cast_JSTypedArray_a076(receiver, SourceLocation::CurrentIfDebug());
            let kind =
                JSObject::GetElementsKind(&raw const (*typed_array.op_arrow().op_arrow().op_arrow()).base.base.base);
            let mut out_of_bounds: bool = false;
            let mut len = JSTypedArray::GetLengthOrOutOfBounds(
                typed_array.op_arrow().op_arrow().op_arrow(),
                &raw mut out_of_bounds,
            );
            if out_of_bounds
                || JSArrayBufferView::WasDetached(
                    typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                )
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String_(
                            Isolate::factory(isolate),
                            message_template::kTypedArrayDetachedErrorOperation,
                            FactoryBase_Factory::NewStringFromAsciiChecked(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                c"iteration".as_ptr(),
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
                return MaybeDirectHandle_Object::new();
            }
            if !max_count_out.is_null() {
                *max_count_out = len;
            }
            let is_resizable = JSArrayBufferView::IsVariableLength(
                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u8(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_f85aa { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_f85aa::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_i8(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i8>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f::call_i8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u16(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_7be2e { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_7be2e::call_u16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_i16(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i16>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_d34ab { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_d34ab::call_i16(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u32(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u32>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_317a8 { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_317a8::call_u32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_i32(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<i32>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_533d1 { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_533d1::call_i32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u8(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u8>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_79d71 { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_43::call(
                            &raw const int_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_79d71::call_u8(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_f32(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f32>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd::call_f32(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_f64(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<f64>())),
                        );
                        let cast = internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_71d80 { _empty: 0 };
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_71d80::call_f64(
                                &raw const cast,
                                val,
                            ),
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
                        && (!max_count.__Cr_to_bool_const_8ddb6()
                            || i < *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count))
                    {
                        let val = ReadUnalignedValue_u16(
                            (JSTypedArray::DataPtr(typed_array.op_arrow().op_arrow().op_arrow()) as usize)
                                .wrapping_add(i.wrapping_mul(size_of::<u16>())),
                        );
                        if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                            &raw const double_visitor,
                            fp16_ieee_to_fp32_value(val) as f64,
                        ) {
                            CloseFreshArrayIterator(
                                isolate,
                                DirectHandle_JSReceiver::new_JSTypedArray_DirectHandle_JSTypedArray(typed_array),
                                i.wrapping_add(1) as f64,
                            );
                            return MaybeDirectHandle_Object::new();
                        }
                        len = if is_resizable {
                            JSTypedArray::GetLengthOrOutOfBounds(
                                typed_array.op_arrow().op_arrow().op_arrow(),
                                &raw mut out_of_bounds,
                            )
                        } else {
                            len
                        };
                        if out_of_bounds
                            || JSArrayBufferView::WasDetached(
                                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView
                            )
                        {
                            Isolate::Throw(
                                isolate,
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Factory::NewTypeError_Handle_String_(
                                        Isolate::factory(isolate),
                                        message_template::kTypedArrayDetachedErrorOperation,
                                        FactoryBase_Factory::NewStringFromAsciiChecked(
                                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                            c"iteration".as_ptr(),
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
                            return MaybeDirectHandle_Object::new();
                        }
                        i = i.wrapping_add(1);
                    }
                    return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
                        isolate,
                        root_index::kUndefinedValue,
                    ));
                }
                _ => {}
            }
        }
    }
    if IsUndefined(iterator_fn.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_JSReceiver(
                    Isolate::factory(isolate__),
                    message_template::kNotIterable,
                    receiver,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut iterator_obj = DirectHandle_Object::new();
    if !Execution::Call(
        isolate,
        iterator_fn,
        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        Vector_const_DirectHandle_Object::new(),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut iterator_obj)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    if !IsJSReceiver(iterator_obj.op_deref()) {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kNotAnIterator,
                    iterator_obj,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let iterator = Cast_JSReceiver_Object_DirectHandle(iterator_obj, SourceLocation::CurrentIfDebug());
    // Medium fast path for JSArrayIterator.
    if IsJSArrayIterator(iterator.op_deref().base)
        && Map::prototype(HeapObject::map(iterator.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow())
            .base
            .base
            .op_eq_1_usize(
                Context::initial_array_iterator_prototype(
                    Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
                )
                .base
                .base,
            )
        && Protectors::IsArrayIteratorLookupChainIntact(isolate)
        && Protectors::IsNoElementsIntact(isolate)
    {
        let array_iterator = Cast_JSArrayIterator_af93(iterator, SourceLocation::CurrentIfDebug());
        if JSArrayIterator::kind(array_iterator.op_arrow().op_arrow().op_arrow()) == iteration_kind::kValues {
            let iterated_object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    JSArrayIterator::iterated_object(array_iterator.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                isolate,
            );
            if IsJSArray(iterated_object.op_deref()) {
                let array = Cast_JSArray_Object_DirectHandle(iterated_object, SourceLocation::CurrentIfDebug());
                let kind = JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
                // Holey arrays are only supported if there are no properties on the
                // lookup chain.
                if IsFastElementsKind(kind)
                    && (!IsHoleyElementsKind(kind)
                        || JSArray::HasArrayPrototype(array.op_arrow().op_arrow().op_arrow(), isolate))
                {
                    let elements = DirectHandle_FixedArrayBase::new_FixedArrayBase(handle_FixedArrayBase(
                        JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                        isolate,
                    ));
                    let mut len: u32 = 0;
                    let mut current_index: u32 = 0;
                    let mut switch_to_protocol: bool = false;
                    if Object::ToUint32(JSArray::length(array.op_arrow().op_arrow().op_arrow()).base, &raw mut len)
                        && Object::ToUint32(
                            JSArrayIterator::next_index(array_iterator.op_arrow().op_arrow().op_arrow()).base,
                            &raw mut current_index,
                        )
                    {
                        if !max_count_out.is_null() {
                            *max_count_out = len as usize;
                        }
                        let mut obj_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                            isolate,
                        );
                        {
                            let mut no_js = optional_DisallowJavascriptExecution::new();
                            let _no_js = rt::guard(&raw mut no_js);
                            while current_index < len {
                                // Synchronize the iterator from our state.
                                let next_index: u32 = current_index.wrapping_add(1);
                                let num = FactoryBase_Factory::NewNumberFromUint_0(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                    next_index,
                                );
                                JSArrayIterator::set_next_index(
                                    array_iterator.op_arrow().op_arrow().op_arrow(),
                                    num.op_deref(),
                                    UPDATE_WRITE_BARRIER,
                                );
                                if kind == PACKED_SMI_ELEMENTS {
                                    let smi_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                                    let obj = TaggedArrayBase_FixedArray_Object::get(
                                        smi_elements.op_arrow().op_arrow().op_arrow()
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
                                    let smi_elements = Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                                    let obj = TaggedArrayBase_FixedArray_Object::get(
                                        smi_elements.op_arrow().op_arrow().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !__RT_impl_Runtime_IterableForEach_Lambda_61::call(
                                            &raw const generic_visitor,
                                            DirectHandle_Object::new_Object(Isolate::root_handle(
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
                                        Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
                                    if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().op_arrow().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else if kind == HOLEY_DOUBLE_ELEMENTS {
                                    let double_elements =
                                        Cast_FixedDoubleArray_f578(elements, SourceLocation::CurrentIfDebug());
                                    if FixedDoubleArray::is_the_hole(
                                        double_elements.op_arrow().op_arrow().op_arrow(),
                                        current_index,
                                    ) || FixedDoubleArray::is_undefined(
                                        double_elements.op_arrow().op_arrow().op_arrow(),
                                        current_index,
                                    ) {
                                        if !__RT_impl_Runtime_IterableForEach_Lambda_61::call(
                                            &raw const generic_visitor,
                                            DirectHandle_Object::new_Object(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else if !__RT_impl_Runtime_IterableForEach_Lambda_52::call(
                                        &raw const double_visitor,
                                        FixedDoubleArray::get_scalar(
                                            double_elements.op_arrow().op_arrow().op_arrow(),
                                            current_index,
                                        ),
                                    ) {
                                        break;
                                    }
                                } else {
                                    let fast_elements =
                                        Cast_FixedArray_ec10(elements, SourceLocation::CurrentIfDebug());
                                    let obj = TaggedArrayBase_FixedArray_Object::get(
                                        fast_elements.op_arrow().op_arrow().op_arrow()
                                            as *const TaggedArrayBase_FixedArray_Object,
                                        current_index,
                                    );
                                    if IsTheHole(obj) {
                                        if !__RT_impl_Runtime_IterableForEach_Lambda_61::call(
                                            &raw const generic_visitor,
                                            DirectHandle_Object::new_Object(Isolate::root_handle(
                                                isolate,
                                                root_index::kUndefinedValue,
                                            )),
                                        ) {
                                            break;
                                        }
                                    } else {
                                        DirectHandle_Object::SetValue(&raw mut obj_handle, obj);
                                        if !IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146::call(
                                            &raw const dispatch,
                                            obj_handle,
                                        ) {
                                            break;
                                        }
                                    }
                                }
                                let mut actual_next_index: u32 = 0;
                                // Synchronize back our state from the iterator.
                                if Object::ToUint32(
                                    JSArrayIterator::next_index(array_iterator.op_arrow().op_arrow().op_arrow()).base,
                                    &raw mut actual_next_index,
                                ) {
                                    current_index = actual_next_index.wrapping_sub(1);
                                } else {
                                    switch_to_protocol = true;
                                    break;
                                }
                                if !Object::ToUint32(
                                    JSArray::length(array.op_arrow().op_arrow().op_arrow()).base,
                                    &raw mut len,
                                ) {
                                    switch_to_protocol = true;
                                    break;
                                }
                                // Check if all the required invariants still hold.
                                if !IsJSArrayIterator(iterator.op_deref().base)
                                    || Map::prototype(
                                        HeapObject::map(iterator.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                            .op_arrow(),
                                    )
                                    .base
                                    .base
                                    .op_ne_1_usize(
                                        Context::initial_array_iterator_prototype(
                                            Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context,
                                        )
                                        .base
                                        .base,
                                    )
                                    || !Protectors::IsArrayIteratorLookupChainIntact(isolate)
                                    || !Protectors::IsNoElementsIntact(isolate)
                                    || !IsJSArray(iterated_object.op_deref())
                                    || (IsHoleyElementsKind(kind)
                                        && !JSArray::HasArrayPrototype(array.op_arrow().op_arrow().op_arrow(), isolate))
                                    || kind
                                        != JSObject::GetElementsKind(
                                            array.op_arrow().op_arrow().op_arrow() as *const JSObject
                                        )
                                    || JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject)
                                        .base
                                        .base
                                        .op_ne_1_usize(elements.op_deref().base.base)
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
                                return MaybeDirectHandle_Object::new();
                            }
                        } else {
                            let num = FactoryBase_Factory::NewNumberFromUint_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                kMaxUInt32,
                            );
                            JSArrayIterator::set_next_index(
                                array_iterator.op_arrow().op_arrow().op_arrow(),
                                num.op_deref(),
                                UPDATE_WRITE_BARRIER,
                            );
                            return MaybeDirectHandle_Object::new_Object(Isolate::root_handle(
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
    let mut next_method = DirectHandle_Object::new();
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(iterator),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::next_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut next_method)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut count: usize = 0;
    let iterator_result_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        Context::iterator_result_map(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    // Create a new handle so we can reuse it.
    let mut next_value_handle = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        isolate,
    );
    loop {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        let result = IteratorStep(isolate, iterator, next_method, iterator_result_map);
        if result.is_null() {
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle_Object::new();
            }
            break;
        }
        let result_obj: DirectHandle_JSReceiver = result.ToHandleChecked();
        if HeapObject::map(result_obj.op_arrow().op_arrow().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq_1_usize(iterator_result_map.op_deref().base.base)
        {
            let iter_result = Cast_JSIteratorResult_dd43(result_obj, SourceLocation::CurrentIfDebug());
            DirectHandle_Object::SetValue(
                &raw mut next_value_handle,
                JSIteratorResult::value(iter_result.op_arrow().op_arrow().op_arrow()),
            );
        } else {
            // https://tc39.es/ecma262/#sec-iteratorvalue
            let mut value_handle = DirectHandle_Object::new();
            if !Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(result_obj),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut value_handle)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            DirectHandle_Object::SetValue(&raw mut next_value_handle, value_handle.op_deref());
        }
        if max_count.base.base.base.base.base.__Cr_has_value_const_914d6() {
            count = count.wrapping_add(1);
            if count > *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_count) {
                if !max_count_out.is_null() {
                    *max_count_out = count;
                }
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kStackOverflow)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                IteratorClose(isolate, iterator);
                return MaybeDirectHandle_Object::new();
            }
        }
        if !IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146::call(&raw const dispatch, next_value_handle) {
            // 7.4.13 IfAbruptCloseIterator (value, iteratorRecord)
            // The dispatch failed (visitor threw). We must close the iterator.
            IteratorClose(isolate, iterator);
            return MaybeDirectHandle_Object::new();
        }
    }
    if !max_count_out.is_null() {
        *max_count_out = count;
    }
    MaybeDirectHandle_Object::new_Object(Isolate::root_handle(isolate, root_index::kUndefinedValue))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146 {
    pub double_visitor: *mut Builtin_Impl_MathSumPrecise_Lambda_49,
    pub generic_visitor: *mut Builtin_Impl_MathSumPrecise_Lambda_55,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146 {
    pub double_visitor: *mut __RT_impl_Runtime_IterableForEach_Lambda_52,
    pub generic_visitor: *mut __RT_impl_Runtime_IterableForEach_Lambda_61,
}

impl IterableForEach_0_Lambda_Lambda_Lambda_Lambda_146 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: DirectHandle_Object) -> bool {
        if IsSmi_Tagged_Object(obj.op_deref()) {
            Builtin_Impl_MathSumPrecise_Lambda_49::call((*this).double_visitor, Smi::ToInt(obj.op_deref()) as f64)
        } else if IsHeapNumber(obj.op_deref()) {
            Builtin_Impl_MathSumPrecise_Lambda_49::call(
                (*this).double_visitor,
                Object::NumberValue_Tagged_HeapNumber(Cast_HeapNumber_Object_Tagged(
                    obj.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )),
            )
        } else {
            Builtin_Impl_MathSumPrecise_Lambda_55::call((*this).generic_visitor, obj)
        }
    }
}

impl IterableForEach_1_Lambda_Lambda_Lambda_Lambda_146 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: DirectHandle_Object) -> bool {
        if IsSmi_Tagged_Object(obj.op_deref()) {
            __RT_impl_Runtime_IterableForEach_Lambda_52::call((*this).double_visitor, Smi::ToInt(obj.op_deref()) as f64)
        } else if IsHeapNumber(obj.op_deref()) {
            __RT_impl_Runtime_IterableForEach_Lambda_52::call(
                (*this).double_visitor,
                Object::NumberValue_Tagged_HeapNumber(Cast_HeapNumber_Object_Tagged(
                    obj.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )),
            )
        } else {
            __RT_impl_Runtime_IterableForEach_Lambda_61::call((*this).generic_visitor, obj)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f0bb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_533d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_f85aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_79d71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_29352 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_7be2e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_2527b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_71d80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f4e9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_9e5c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_ca44d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_d34ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_317a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f6575 {
    pub _empty: u8,
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_29352 {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> f64 { strict_cast_f64_f64_f64(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_ca44d {
    #[inline]
    pub unsafe fn call_f32(this: *const Self, v: f32) -> f64 { strict_cast_f64_f32_f32(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_9e5c5 {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, v: i32) -> i32 { strict_cast_i32_i32_i32(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_a3f0b {
    #[inline]
    pub unsafe fn call_i16(this: *const Self, v: i16) -> i32 { strict_cast_i32_i16_i16(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f4e9a {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, v: i8) -> i32 { strict_cast_i32_i8_i8(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f0bb7 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, v: u8) -> i32 { strict_cast_i32_u8_u8(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_f6575 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, v: u8) -> i32 { strict_cast_i32_u8_u8(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_42d51 {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, v: u32) -> f64 { strict_cast_f64_u32_u32(v) }
}

impl internal_IterableForEach_0_Lambda_Lambda_Lambda_Lambda_343_2527b {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, v: u16) -> i32 { strict_cast_i32_u16_u16(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_71d80 {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> f64 { strict_cast_f64_f64_f64(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_43fcd {
    #[inline]
    pub unsafe fn call_f32(this: *const Self, v: f32) -> f64 { strict_cast_f64_f32_f32(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_533d1 {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, v: i32) -> i32 { strict_cast_i32_i32_i32(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_d34ab {
    #[inline]
    pub unsafe fn call_i16(this: *const Self, v: i16) -> i32 { strict_cast_i32_i16_i16(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_e3b5f {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, v: i8) -> i32 { strict_cast_i32_i8_i8(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_f85aa {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, v: u8) -> i32 { strict_cast_i32_u8_u8(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_79d71 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, v: u8) -> i32 { strict_cast_i32_u8_u8(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_317a8 {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, v: u32) -> f64 { strict_cast_f64_u32_u32(v) }
}

impl internal_IterableForEach_1_Lambda_Lambda_Lambda_Lambda_343_7be2e {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, v: u16) -> i32 { strict_cast_i32_u16_u16(v) }
}
