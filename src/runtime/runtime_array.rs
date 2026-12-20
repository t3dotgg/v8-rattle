// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-array.cc

use crate::include::v8_maybe::{Maybe_bool, Maybe_f64, Maybe_isize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isfinite_f64;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{allocation_type, kMaxUInt32, new_js_object_type};
use crate::src::execution::arguments::{JavaScriptArguments, RuntimeArguments};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_HeapObject, DirectHandle_InterceptorInfo, DirectHandle_JSAny,
    DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_Name, DirectHandle_Object, HandleScope, Handle_Object,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_AllocationSite;
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    Cast_AllocationSite_8896, Cast_JSArray_JSObject_Handle, Cast_JSArray_JSReceiver_Tagged,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_JSObject_JSReceiver_Tagged,
};
use crate::src::objects::elements::{ArrayConstructInitializeElements, ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::elements_kind::{ElementsKind, GetHoleyElementsKind, IsFastElementsKind};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsAllocationSite_Tagged_HeapObject, IsJSArray, IsJSArray_Tagged_HeapObject,
    IsJSGlobalProxy_Tagged_HeapObject,
};
use crate::src::objects::instance_type::JS_ARRAY_TYPE;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{ALLOW_CONVERTED_DOUBLE_ELEMENTS, IsSpecialReceiverMap, Object};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_TransitionElementsKind(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TransitionElementsKind(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TransitionElementsKind(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let to_map = DirectHandle_Map::new_Map(RuntimeArguments::at_Map(&raw const args, 1));
    let to_kind = Map::elements_kind(to_map.op_arrow().op_arrow().op_arrow());
    let this_1 = ElementsAccessor::ForKind(to_kind);
    ((**(this_1 as *const *const ElementsAccessor_vtable)).TransitionElementsKind)(
        this_1,
        isolate,
        rt::same_bytes(object),
        rt::same_bytes(to_map),
    );
    Tagged_Object::new_TaggedImpl_1_usize(object.op_deref().base.base)
}

pub unsafe fn Runtime_TransitionElementsKindWithKind(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TransitionElementsKindWithKind(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TransitionElementsKindWithKind(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let to_kind = RuntimeArguments::smi_value_at(&raw const args, 1) as ElementsKind;
    JSObject::TransitionElementsKind(isolate, object, to_kind);
    Tagged_Object::new_TaggedImpl_1_usize(object.op_deref().base.base)
}

pub unsafe fn Runtime_NewArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewArray(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc: i32 = args.length().wrapping_sub(3);
    // argv points to the arguments constructed by the JavaScript call.
    let mut argv = JavaScriptArguments::new(argc, RuntimeArguments::address_of_arg_at(&raw const args, 0));
    let constructor = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, argc));
    let new_target =
        DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, argc.wrapping_add(1)));
    let type_info =
        DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, argc.wrapping_add(2)));
    let site: MaybeDirectHandle_AllocationSite = if IsAllocationSite_Tagged_HeapObject(type_info.op_deref()) {
        MaybeDirectHandle_AllocationSite::new_AllocationSite(Cast_AllocationSite_8896(
            type_info,
            SourceLocation::CurrentIfDebug(),
        ))
    } else {
        MaybeDirectHandle_AllocationSite::new()
    };
    let factory = Isolate::factory(isolate);
    let mut holey: bool = false;
    let mut can_use_type_feedback: bool = !site.is_null();
    let mut can_inline_array_constructor: bool = true;
    // For arity 1, the constructor call  is treated as `Array(length)` if it is a
    // number, and `Array(single_element_value)` otherwise. For the length call,
    // check various bounds.
    if argv.length() == 1 {
        // Keep in sync with: `ArrayConstructInitializeElements`.
        let arg0 = DirectHandle_Object::new_Object(JavaScriptArguments::at_Object(&raw const argv, 0));
        if IsNumber(arg0.op_deref()) {
            let mut length: u32 = 0;
            if !Object::ToArrayLength(arg0.op_deref(), &raw mut length) {
                // The array is a dictionary in this case.
                can_use_type_feedback = false;
            } else if JSArray::SetLengthWouldNormalize_Heap_ptr(Isolate::heap(isolate), length) {
                // The array is a dictionary in this case.
                can_use_type_feedback = false;
            } else if length != 0 {
                holey = true;
                if length >= JSArray::kInitialMaxFastElementArray as u32 {
                    can_inline_array_constructor = false;
                }
            }
        } else {
            // TODO(jgruber): There's no fundamental reason to disable speculation
            // here. Currently, we have to do so to avoid deopt loops when the
            // constructor is sometimes called with a single Number, sometimes with
            // a single non-number. We could track the variant instead, and disable
            // speculation only when it changes.
            can_use_type_feedback = false;
        }
    }
    let mut initial_map = DirectHandle_Map::new();
    let isolate__ = isolate;
    if !JSFunction::GetDerivedMap(isolate, constructor, new_target).To_Map_DirectHandle_Map_ptr(&raw mut initial_map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let initial_kind: ElementsKind = if can_use_type_feedback {
        AllocationSite::GetElementsKind(site.ToHandleChecked().op_arrow().op_arrow().op_arrow())
    } else {
        Map::elements_kind(initial_map.op_arrow().op_arrow().op_arrow())
    };
    let mut to_kind: ElementsKind = if holey { GetHoleyElementsKind(initial_kind) } else { initial_kind };
    if argv.length() > 1 || (argv.length() == 1 && !IsNumber(JavaScriptArguments::op_index(&raw const argv, 0))) {
        to_kind = JSObject::GetTransitionedElementsKind_FullObjectSlot(
            isolate,
            initial_kind,
            FullObjectSlot::new_usize_ptr(JavaScriptArguments::address_of_arg_at(&raw const argv, 0)),
            argv.length() as u32,
            ALLOW_CONVERTED_DOUBLE_ELEMENTS,
        );
    }
    if to_kind != initial_kind {
        // Update the allocation site info to reflect the advice alteration.
        let mut site_handle = DirectHandle_AllocationSite::new();
        if site.ToHandle_AllocationSite(&raw mut site_handle) {
            AllocationSite::SetElementsKind(site_handle.op_arrow().op_arrow().op_arrow(), to_kind);
        }
    }
    // We should allocate with an initial map that reflects the allocation site
    // advice. Therefore we use AllocateJSObjectFromMap instead of passing
    // the constructor.
    initial_map = DirectHandle_Map::new_Map(Map::AsElementsKind(isolate, initial_map, to_kind));
    // If we don't care to track arrays of to_kind ElementsKind, then
    // don't pass the allocation site for them.
    let mut allocation_site = MaybeDirectHandle_AllocationSite::new();
    if AllocationSite::ShouldTrack(to_kind) {
        allocation_site = site;
    }
    let array = DirectHandle_JSArray::new_JSArray(Cast_JSArray_JSObject_Handle(
        Factory::NewJSObjectFromMap(
            factory,
            initial_map,
            allocation_type::kYoung,
            allocation_site,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    Factory::NewJSArrayStorage_DirectHandle_JSArray(
        factory,
        array,
        0,
        0,
        array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
    );
    let old_kind = JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
    let isolate___2 = isolate;
    if ArrayConstructInitializeElements(isolate, array, &raw mut argv).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut site_handle = DirectHandle_AllocationSite::new();
    if site.ToHandle_AllocationSite(&raw mut site_handle)
        && (old_kind != JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject)
            || !can_use_type_feedback
            || !can_inline_array_constructor)
    {
        // Protect against deopt loops by disabling speculating optimizations in
        // some cases.  If there's no allocation site yet, the optimized code will
        // eventually optimistically try to inline and worst case will deopt and
        // set the allocation site itself, or set the CallIC disable speculation
        // bit.
        AllocationSite::SetSpeculationDisabled(site_handle.op_arrow().op_arrow().op_arrow());
    }
    Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
}

pub unsafe fn Runtime_NormalizeElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NormalizeElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NormalizeElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    rt::check!(
        !JSObject::HasTypedArrayOrRabGsabTypedArrayElements(array.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!array->HasTypedArrayOrRabGsabTypedArrayElements()"
    );
    rt::check!(!IsJSGlobalProxy_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"!IsJSGlobalProxy(*array)");
    JSObject::NormalizeElements(isolate, array);
    Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
}

pub unsafe fn Runtime_GrowArrayElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GrowArrayElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GrowArrayElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let kind = JSObject::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
    rt::check!(IsFastElementsKind(kind), V8_Fatal, c"IsFastElementsKind(kind)");
    let value = RuntimeArguments::smi_value_at(&raw const args, 1);
    if value < 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    let index = value as u32;
    let capacity = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        JSObject::elements(object.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ));
    if index >= capacity {
        let mut has_grown = false;
        let isolate__ = isolate;
        let this_1 = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
        if !Maybe_bool::To(
            &((**(this_1 as *const *const ElementsAccessor_vtable)).GrowCapacity)(
                this_1,
                isolate,
                rt::same_bytes(object),
                index,
            ),
            &raw mut has_grown,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        if !has_grown {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(JSObject::elements(object.op_arrow().op_arrow().op_arrow()).base.base)
}

pub unsafe fn Runtime_ArrayIsArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIsArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIsArray(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let result = Object::IsArray(object);
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_IsArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsArray(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let obj = RuntimeArguments::op_index(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsJSArray(obj)).base.base.base,
    )
}

pub unsafe fn Runtime_ArraySpeciesConstructor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArraySpeciesConstructor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArraySpeciesConstructor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let original_array = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::ArraySpeciesConstructor(isolate, original_array).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_ArrayIncludes_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIncludes_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIncludes_Slow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let search_element = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let from_index = RuntimeArguments::at_Object(&raw const args, 2);
    // Let O be ? ToObject(this value).
    let mut object = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_Handle(
        isolate,
        Handle_Object::new_Tagged_Object_Isolate_ptr(RuntimeArguments::op_index(&raw const args, 0), isolate),
        std::ptr::null::<i8>(),
    )
    .To_JSReceiver(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // Let len be ? ToLength(? Get(O, "length")).
    let mut len: isize = 0;
    if Map::instance_type(HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow())
        == JS_ARRAY_TYPE
    {
        let mut len32: u32 = 0;
        let success = Object::ToArrayLength(
            JSArray::length(
                Cast_JSArray_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .base,
            &raw mut len32,
        );
        len = len32 as isize;
    } else {
        let mut len_ = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut len_)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        let isolate___3 = isolate;
        if !Object::ToLength(isolate, len_).To_Object_DirectHandle_Object_ptr(&raw mut len_) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        len = rt::f64_to_isize(Object::NumberValue_Tagged_Object(len_.op_deref()));
    }
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut index: isize = 0;
    if !IsUndefined(from_index.op_deref()) {
        let mut start_from = 0.0f64;
        let isolate___4 = isolate;
        if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, from_index), &raw mut start_from) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        if start_from >= len as f64 {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        if isfinite_f64(start_from) {
            if start_from < 0.0 {
                index = rt::f64_to_isize(rt::max(start_from + len as f64, 0.0f64));
            } else {
                index = rt::f64_to_isize(start_from);
            }
        }
    }
    // If the receiver is not a special receiver type, and the length is a valid
    // element index, perform fast operation tailored to specific ElementsKinds.
    if !IsSpecialReceiverMap(HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject))
        && len <= JSObject::kMaxElementCount as isize
        && JSObject::PrototypeHasNoElements(
            isolate,
            Cast_JSObject_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()),
        )
    {
        let obj = Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug());
        let elements = JSObject::GetElementsAccessor(obj.op_arrow().op_arrow().op_arrow());
        let result: Maybe_bool = ((**(elements as *const *const ElementsAccessor_vtable)).IncludesValue)(
            elements,
            isolate,
            rt::same_bytes(obj),
            rt::same_bytes(search_element),
            index as usize,
            len as usize,
        );
        if result.IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::ToBoolean(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Maybe_bool::FromJust_const(&raw const result),
            )
            .op_deref()
            .base
            .base,
        );
    }
    // Otherwise, perform slow lookups for special receiver types.
    while index < len {
        {
            let _iteration_hs = rt::scoped(HandleScope::new(isolate));
            // Let elementK be the result of ? Get(O, ! ToString(k)).
            let mut element_k = DirectHandle_Object::new();
            {
                let key = PropertyKey::new(isolate, index as f64);
                let mut it = rt::room!(LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    &raw mut it,
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
                    key,
                    LookupIterator::DEFAULT,
                );
                let isolate___5 = isolate;
                if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut element_k) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                    );
                }
            }
            // If SameValueZero(searchElement, elementK) is true, return true.
            if Object::SameValueZero(search_element.op_deref(), element_k.op_deref()) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
                );
            }
        }
        index = index.wrapping_add(1);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
}

pub unsafe fn Runtime_ArrayIndexOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIndexOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIndexOf(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _hs = rt::scoped(HandleScope::new(isolate));
    let search_element = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let from_index = RuntimeArguments::at_Object(&raw const args, 2);
    // Let O be ? ToObject(this value).
    let mut object = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_Handle(
        isolate,
        RuntimeArguments::at_Object(&raw const args, 0),
        c"Array.prototype.indexOf".as_ptr(),
    )
    .To_JSReceiver(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // Let len be ? ToLength(? Get(O, "length")).
    let mut len: isize = 0;
    if IsJSArray_Tagged_HeapObject(object.op_deref().base) {
        let mut len32: u32 = 0;
        let success = Object::ToArrayLength(
            JSArray::length(
                Cast_JSArray_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .base,
            &raw mut len32,
        );
        len = len32 as isize;
    } else {
        let mut len_ = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut len_)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        let isolate___3 = isolate;
        if !Object::ToLength(isolate, len_).To_Object_DirectHandle_Object_ptr(&raw mut len_) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        len = rt::f64_to_isize(Object::NumberValue_Tagged_Object(len_.op_deref()));
    }
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut start_from: isize = 0;
    let mut fp = 0.0f64;
    let isolate___4 = isolate;
    if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, from_index), &raw mut fp) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    if fp > len as f64 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    if fp >= isize::MIN as f64 {
        start_from = rt::f64_to_isize(fp);
    } else {
        start_from = isize::MIN;
    }
    let mut index: isize = 0;
    if start_from >= 0 {
        index = start_from;
    } else {
        index = len.wrapping_add(start_from);
        if index < 0 {
            index = 0;
        }
    }
    // If the receiver is not a special receiver type, and the length fits
    // uint32_t, perform fast operation tailored to specific ElementsKinds.
    if !IsSpecialReceiverMap(HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject))
        && len <= kMaxUInt32 as isize
        && JSObject::PrototypeHasNoElements(
            isolate,
            Cast_JSObject_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()),
        )
    {
        let obj = Cast_JSObject_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug());
        let elements = JSObject::GetElementsAccessor(obj.op_arrow().op_arrow().op_arrow());
        let result: Maybe_isize = ((**(elements as *const *const ElementsAccessor_vtable)).IndexOfValue)(
            elements,
            isolate,
            rt::same_bytes(obj),
            rt::same_bytes(search_element),
            index as u32 as usize,
            len as u32 as usize,
        );
        if result.IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return FactoryBase_Factory::NewNumberFromInt64_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_isize::FromJust_const(&raw const result),
        )
        .op_deref()
        .base;
    }
    if (*v8_flags.p()).fast_api_indexof.to_bool()
        && Map::has_indexed_interceptor(
            HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        )
        && len <= kMaxUInt32 as isize
    {
        let interceptor = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
            Map::GetIndexedInterceptor(
                HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            ),
            isolate,
        );
        if !InterceptorInfo::non_masking(interceptor.op_arrow().op_arrow().op_arrow())
            && InterceptorInfo::has_index_of(interceptor.op_arrow().op_arrow().op_arrow())
        {
            rt::large!(arguments, PropertyCallbackArguments);
            PropertyCallbackArguments::ctor(
                arguments,
                isolate,
                Cast_JSObject_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()),
            );
            let _arguments = rt::guard(arguments);
            let mut actual_length = len as u32;
            let result = PropertyCallbackArguments::CallIndexedIndexOf(
                arguments,
                isolate,
                interceptor,
                search_element,
                index as u32,
                actual_length,
                &raw mut actual_length,
            );
            let isolate___5 = isolate;
            if Isolate::has_exception(isolate___5) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                );
            }
            if result != kMaxUInt32 {
                return FactoryBase_Factory::NewNumberFromUint_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    result,
                )
                .op_deref()
                .base;
            }
            // The needle was not found in the indexed interceptor, however,
            // we might still need to keep on searching in case the length value
            // is bigger than the number of elements in the indexed interceptor.
            if len <= actual_length as isize {
                // The interceptor covers the whole range.
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
            }
            if JSObject::PrototypeHasNoElements(
                isolate,
                Cast_JSObject_JSReceiver_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()),
            ) {
                return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
            }
            // Keep on searching.
            index = actual_length as isize;
        }
    }
    // Otherwise, perform slow lookups for special receiver types.
    while index < len {
        'next: {
            let _iteration_hs = rt::scoped(HandleScope::new(isolate));
            // Let elementK be the result of ? Get(O, ! ToString(k)).
            let mut element_k = DirectHandle_Object::new();
            {
                let key = PropertyKey::new(isolate, index as f64);
                let mut it = rt::room!(LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    &raw mut it,
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
                    key,
                    LookupIterator::DEFAULT,
                );
                let present = JSReceiver::HasProperty(&raw mut it);
                if present.IsEmpty() {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
                if !Maybe_bool::FromJust_const(&raw const present) {
                    break 'next;
                }
                let isolate___6 = isolate;
                if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut element_k) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
                    );
                }
                if Object::StrictEquals(search_element.op_deref(), element_k.op_deref()) {
                    return FactoryBase_Factory::NewNumberFromInt64_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        index,
                    )
                    .op_deref()
                    .base;
                }
            }
        }
        index = index.wrapping_add(1);
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base)
}
