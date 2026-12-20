// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-array.cc

use crate::instance_types;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isfinite_f64;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, kMaxUInt32, new_js_object_type};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::elements::{ArrayConstructInitializeElements, ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::elements_kind::{ElementsKind, GetHoleyElementsKind, IsFastElementsKind};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsAllocationSite_Tagged_HeapObject, IsJSArray, IsJSArray_Tagged_HeapObject,
    IsJSGlobalProxy_Tagged_HeapObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{ALLOW_CONVERTED_DOUBLE_ELEMENTS, IsSpecialReceiverMap, Object};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_TransitionElementsKind(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_TransitionElementsKind(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TransitionElementsKind(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let to_map = DirectHandle::<Map>::internal_new_T_674_f08ef(args.at::<Map>(1));
    let to_kind = Map::elements_kind(to_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let this_1 = ElementsAccessor::ForKind(to_kind);
    ((**(this_1 as *const *const ElementsAccessor_vtable)).TransitionElementsKind)(
        this_1,
        isolate,
        rt::same_bytes(object),
        rt::same_bytes(to_map),
    );
    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_TransitionElementsKindWithKind(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_TransitionElementsKindWithKind(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TransitionElementsKindWithKind(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let to_kind = args.smi_value_at(1) as ElementsKind;
    JSObject::TransitionElementsKind(isolate, object, to_kind);
    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_NewArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewArray(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc = args.length().wrapping_sub(3);
    // argv points to the arguments constructed by the JavaScript call.
    let mut argv = Arguments::<1>::new(argc, args.address_of_arg_at(0));
    let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(argc));
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(argc.wrapping_add(1)));
    let type_info = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.at::<HeapObject>(argc.wrapping_add(2)));
    let site: MaybeDirectHandle<AllocationSite> =
        if IsAllocationSite_Tagged_HeapObject(type_info.internal_op_deref_const_e170f()) {
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                internal_Cast_T_SourceLocation_520_cef79::<HeapObject, AllocationSite>(
                    type_info,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else {
            MaybeDirectHandle::<AllocationSite>::new()
        };
    let factory = Isolate::factory(isolate);
    // If called through new, new.target can be:
    // - a subclass of constructor,
    // - a proxy wrapper around constructor, or
    // - the constructor itself.
    // If called through Reflect.construct, it's guaranteed to be a constructor by
    // REFLECT_CONSTRUCT_PREPARE.
    let mut holey = false;
    let mut can_use_type_feedback = !site.is_null();
    let mut can_inline_array_constructor = true;
    // For arity 1, the constructor call  is treated as `Array(length)` if it is a
    // number, and `Array(single_element_value)` otherwise. For the length call,
    // check various bounds.
    if argv.length() == 1 {
        // Keep in sync with: `ArrayConstructInitializeElements`.
        let arg0 = DirectHandle::<Object>::internal_new_T_674_f08ef(argv.at::<Object>(0));
        if IsNumber(arg0.internal_op_deref_const_1a7e3()) {
            let mut length: u32 = 0;
            if !Object::ToArrayLength(arg0.internal_op_deref_const_1a7e3(), &raw mut length) {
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
    let mut initial_map = DirectHandle::<Map>::new();
    let isolate_2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, constructor, new_target).internal_To_T_const_85_50569(&raw mut initial_map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let initial_kind: ElementsKind = if can_use_type_feedback {
        AllocationSite::GetElementsKind(site.ToHandleChecked().op_arrow().internal_op_arrow_const_e867b().op_arrow())
    } else {
        Map::elements_kind(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    };
    let mut to_kind: ElementsKind = if holey { GetHoleyElementsKind(initial_kind) } else { initial_kind };
    if argv.length() > 1 || (argv.length() == 1 && !IsNumber(argv.op_index(0))) {
        to_kind = JSObject::GetTransitionedElementsKind_FullObjectSlot(
            isolate,
            initial_kind,
            FullObjectSlot::new_usize_ptr(argv.address_of_arg_at(0)),
            argv.length() as u32,
            ALLOW_CONVERTED_DOUBLE_ELEMENTS,
        );
    }
    if to_kind != initial_kind {
        // Update the allocation site info to reflect the advice alteration.
        let mut site_handle = DirectHandle::<AllocationSite>::new();
        if site.internal_ToHandle_T_const_282_87837(&raw mut site_handle) {
            AllocationSite::SetElementsKind(site_handle.op_arrow().internal_op_arrow_const_e867b().op_arrow(), to_kind);
        }
    }
    // We should allocate with an initial map that reflects the allocation site
    // advice. Therefore we use AllocateJSObjectFromMap instead of passing
    // the constructor.
    initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::AsElementsKind(isolate, initial_map, to_kind));
    // If we don't care to track arrays of to_kind ElementsKind, then
    // don't pass the allocation site for them.
    let mut allocation_site = MaybeDirectHandle::<AllocationSite>::new();
    if AllocationSite::ShouldTrack(to_kind) {
        allocation_site = site;
    }
    let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        JSObject,
        JSArray,
    >(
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
    let old_kind =
        JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let isolate_3 = isolate;
    if ArrayConstructInitializeElements(isolate, array, &raw mut argv).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut site_handle = DirectHandle::<AllocationSite>::new();
    if site.internal_ToHandle_T_const_282_87837(&raw mut site_handle)
        && (old_kind
            != JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
            || !can_use_type_feedback
            || !can_inline_array_constructor)
    {
        // Protect against deopt loops by disabling speculating optimizations in
        // some cases.  If there's no allocation site yet, the optimized code will
        // eventually optimistically try to inline and worst case will deopt and
        // set the allocation site itself, or set the CallIC disable speculation
        // bit.
        AllocationSite::SetSpeculationDisabled(site_handle.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    }
    Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_NormalizeElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NormalizeElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NormalizeElements(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    rt::check!(
        !JSObject::HasTypedArrayOrRabGsabTypedArrayElements(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
        ),
        V8_Fatal,
        c"!array->HasTypedArrayOrRabGsabTypedArrayElements()"
    );
    rt::check!(
        !IsJSGlobalProxy_Tagged_HeapObject(array.internal_op_deref_const_6bcd5().base),
        V8_Fatal,
        c"!IsJSGlobalProxy(*array)"
    );
    JSObject::NormalizeElements(isolate, array);
    Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base)
}

/// GrowArrayElements grows fast kind elements and returns a sentinel Smi if the
/// object was normalized or if the key is negative.
pub unsafe fn Runtime_GrowArrayElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // GrowArrayElements grows fast kind elements and returns a sentinel Smi if the
    // object was normalized or if the key is negative.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GrowArrayElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GrowArrayElements(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let kind = JSObject::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    rt::check!(IsFastElementsKind(kind), V8_Fatal, c"IsFastElementsKind(kind)");
    let value = args.smi_value_at(1);
    if value < 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    let index = value as u32;
    let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ));
    if index >= capacity {
        let mut has_grown = false;
        let isolate_2 = isolate;
        let this_1 = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &((**(this_1 as *const *const ElementsAccessor_vtable)).GrowCapacity)(
                this_1,
                isolate,
                rt::same_bytes(object),
                index,
            ),
            &raw mut has_grown,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        if !has_grown {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
    )
}

/// ES6 22.1.2.2 Array.isArray
pub unsafe fn Runtime_ArrayIsArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 22.1.2.2 Array.isArray
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIsArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIsArray(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let result = Object::IsArray(object);
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_IsArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsArray(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let obj = args.op_index(0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsJSArray(obj)).base.base.base,
    )
}

pub unsafe fn Runtime_ArraySpeciesConstructor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ArraySpeciesConstructor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArraySpeciesConstructor(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let original_array = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::ArraySpeciesConstructor(isolate, original_array).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// ES7 22.1.3.11 Array.prototype.includes
pub unsafe fn Runtime_ArrayIncludes_Slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES7 22.1.3.11 Array.prototype.includes
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIncludes_Slow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIncludes_Slow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let search_element = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let from_index = args.at::<Object>(2);
    // Let O be ? ToObject(this value).
    let mut object = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_Handle(
        isolate,
        Handle::<Object>::new_Tagged_Object_Isolate_ptr(args.op_index(0), isolate),
        std::ptr::null::<i8>(),
    )
    .internal_To_T_const_85_50569(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // Let len be ? ToLength(? Get(O, "length")).
    let len: isize = if Map::instance_type(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    ) == instance_types::JS_ARRAY_TYPE
    {
        let mut len32: u32 = 0;
        Object::ToArrayLength(
            JSArray::length(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSArray>(
                    object.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base,
            &raw mut len32,
        );
        len32 as isize
    } else {
        let mut len_ = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut len_)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        let isolate_4 = isolate;
        if !Object::ToLength(isolate, len_).internal_To_T_const_85_50569(&raw mut len_) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        rt::f64_to_isize(Object::NumberValue_Tagged_Object(len_.internal_op_deref_const_1a7e3()))
    };
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut index: isize = 0;
    if !IsUndefined(from_index.internal_op_deref_const_2e33d()) {
        let mut start_from = 0.0f64;
        let isolate_5 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, from_index),
            &raw mut start_from,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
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
    if !IsSpecialReceiverMap(HeapObject::map(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
    )) && len <= JSObject::kMaxElementCount as isize
        && JSObject::PrototypeHasNoElements(
            isolate,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                object.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    {
        let obj =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(object, SourceLocation::CurrentIfDebug());
        let elements = JSObject::GetElementsAccessor(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let result: Maybe<bool> = ((**(elements as *const *const ElementsAccessor_vtable)).IncludesValue)(
            elements,
            isolate,
            rt::same_bytes(obj),
            rt::same_bytes(search_element),
            index as usize,
            len as usize,
        );
        if result.v8_IsEmpty_const_ccf13() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        );
    }
    // Otherwise, perform slow lookups for special receiver types.
    while index < len {
        {
            let _iteration_hs = rt::scoped(HandleScope::new(isolate));
            // Let elementK be the result of ? Get(O, ! ToString(k)).
            let mut element_k = DirectHandle::<Object>::new();
            {
                let key = PropertyKey::new(isolate, index as f64);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
                    key,
                    LookupIterator::DEFAULT,
                );
                let isolate_6 = isolate;
                if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut element_k) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                    );
                }
            }
            // If SameValueZero(searchElement, elementK) is true, return true.
            if Object::SameValueZero(
                search_element.internal_op_deref_const_1a7e3(),
                element_k.internal_op_deref_const_1a7e3(),
            ) {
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIndexOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIndexOf(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _hs = rt::scoped(HandleScope::new(isolate));
    let search_element = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let from_index = args.at::<Object>(2);
    // Let O be ? ToObject(this value).
    let mut object = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_Handle(isolate, args.at::<Object>(0), c"Array.prototype.indexOf".as_ptr())
        .internal_To_T_const_85_50569(&raw mut object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // Let len be ? ToLength(? Get(O, "length")).
    let len: isize = if IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
        let mut len32: u32 = 0;
        Object::ToArrayLength(
            JSArray::length(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSArray>(
                    object.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base,
            &raw mut len32,
        );
        len32 as isize
    } else {
        let mut len_ = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut len_)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        let isolate_4 = isolate;
        if !Object::ToLength(isolate, len_).internal_To_T_const_85_50569(&raw mut len_) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        rt::f64_to_isize(Object::NumberValue_Tagged_Object(len_.internal_op_deref_const_1a7e3()))
    };
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut fp = 0.0f64;
    let isolate_5 = isolate;
    if !Maybe::<f64>::v8_To_T_const_78c1d(&Object::IntegerValue_Object_Handle(isolate, from_index), &raw mut fp) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    if fp > len as f64 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    let start_from: isize = if fp >= isize::MIN as f64 { rt::f64_to_isize(fp) } else { isize::MIN };
    let mut index: isize;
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
    if !IsSpecialReceiverMap(HeapObject::map(
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
    )) && len <= kMaxUInt32 as isize
        && JSObject::PrototypeHasNoElements(
            isolate,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                object.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    {
        let obj =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(object, SourceLocation::CurrentIfDebug());
        let elements = JSObject::GetElementsAccessor(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let result: Maybe<isize> = ((**(elements as *const *const ElementsAccessor_vtable)).IndexOfValue)(
            elements,
            isolate,
            rt::same_bytes(obj),
            rt::same_bytes(search_element),
            index as u32 as usize,
            len as u32 as usize,
        );
        if result.v8_IsEmpty_const_ccf13() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return FactoryBase::<Factory>::NewNumberFromInt64_0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<isize>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_8c205()
        .base;
    }
    if (*v8_flags.p()).fast_api_indexof.to_bool()
        && Map::has_indexed_interceptor(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        && len <= kMaxUInt32 as isize
    {
        let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
            Map::GetIndexedInterceptor(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            isolate,
        );
        if !InterceptorInfo::non_masking(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && InterceptorInfo::has_index_of(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            rt::local!(arguments, PropertyCallbackArguments);
            PropertyCallbackArguments::ctor(
                arguments,
                isolate,
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                    object.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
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
            // An exception was thrown in the interceptor. Propagate.
            let isolate_6 = isolate;
            if Isolate::has_exception(isolate_6) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                );
            }
            if result != kMaxUInt32 {
                return FactoryBase::<Factory>::NewNumberFromUint::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    result,
                )
                .internal_op_deref_const_fd519()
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
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                    object.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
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
            let mut element_k = DirectHandle::<Object>::new();
            {
                let key = PropertyKey::new(isolate, index as f64);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
                    key,
                    LookupIterator::DEFAULT,
                );
                let present = JSReceiver::HasProperty(it);
                if present.v8_IsEmpty_const_ccf13() {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
                if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const present) {
                    break 'next;
                }
                let isolate_7 = isolate;
                if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut element_k) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
                    );
                }
                if Object::StrictEquals(
                    search_element.internal_op_deref_const_1a7e3(),
                    element_k.internal_op_deref_const_1a7e3(),
                ) {
                    return FactoryBase::<Factory>::NewNumberFromInt64_0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        index,
                    )
                    .internal_op_deref_const_8c205()
                    .base;
                }
            }
        }
        index = index.wrapping_add(1);
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base)
}
