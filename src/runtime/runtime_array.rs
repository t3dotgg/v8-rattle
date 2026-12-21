// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-array.cc

use crate::instance_types;
use crate::lib::math::isfinite_f64;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationType, MAX_UINT32, NewJSObjectType};
use crate::src::execution::arguments::{JavaScriptArguments, RuntimeArguments};
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_4, maybe_return, return_failure_if_exception_detector, return_result_or_failure,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::ArrayStorageAllocationMode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::elements::{ElementsAccessor, array_construct_initialize_elements};
use crate::src::objects::elements_kind::{ElementsKind, get_holey_elements_kind, is_fast_elements_kind};
use crate::src::objects::heap_object::{
    HeapObject, is_allocation_site_heap_object, is_js_array, is_js_array_heap_object, is_js_global_proxy_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{EnsureElementsMode, Object, is_special_receiver_map};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_transition_elements_kind(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_transition_elements_kind_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_transition_elements_kind_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let to_map = <DirectHandle<Map>>::from_handle(args.at::<Map, Handle_2<Map>>(1));
    let to_kind = to_map.elements_kind();
    ElementsAccessor::for_kind(to_kind).transition_elements_kind(isolate, object, to_map);
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_transition_elements_kind_with_kind(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_transition_elements_kind_with_kind_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_transition_elements_kind_with_kind_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let to_kind = ElementsKind::from_raw(args.smi_value_at(1) as u8);
    JSObject::transition_elements_kind(isolate, object, to_kind);
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_new_array(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_array_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(3, args.length());
    let argc = args.length().wrapping_sub(3);
    // argv points to the arguments constructed by the JavaScript call.
    let mut argv = JavaScriptArguments::new(argc, args.address_of_arg_at(0));
    let constructor = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(argc));
    let new_target =
        <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(argc.wrapping_add(1)));
    let type_info =
        <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(argc.wrapping_add(2)));
    let site: MaybeDirectHandle<AllocationSite> = if is_allocation_site_heap_object(type_info.deref_heap_object()) {
        MaybeDirectHandle::from_direct_handle(cast::<AllocationSite, HeapObject, _, DirectHandle<AllocationSite>>(
            type_info,
        ))
    } else {
        MaybeDirectHandle::<AllocationSite>::new()
    };
    let factory = isolate.factory();
    // If called through new, new.target can be:
    // - a subclass of constructor,
    // - a proxy wrapper around constructor, or
    // - the constructor itself.
    // If called through Reflect.construct, it's guaranteed to be a constructor by
    // REFLECT_CONSTRUCT_PREPARE.
    // DCHECK(IsConstructor(*new_target));
    let mut holey = false;
    let mut can_use_type_feedback = !site.is_null();
    let mut can_inline_array_constructor = true;
    // For arity 1, the constructor call  is treated as `Array(length)` if it is a
    // number, and `Array(single_element_value)` otherwise. For the length call,
    // check various bounds.
    if argv.length() == 1 {
        // Keep in sync with: `array_construct_initialize_elements`.
        let arg0 = DirectHandle::<Object, Handle<Object>>::from_handle(argv.at::<Object, Handle<Object>>(0));
        if is_number(arg0.deref_object()) {
            let mut length: u32 = 0;
            if !Object::to_array_length(arg0.deref_object(), length.p()) {
                // The array is a dictionary in this case.
                can_use_type_feedback = false;
            } else if JSArray::set_length_would_normalize_heap(isolate.heap_mut(), length) {
                // The array is a dictionary in this case.
                can_use_type_feedback = false;
            } else if length != 0 {
                holey = true;
                if length >= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY as u32 {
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
    let mut initial_map = <DirectHandle<Map>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        initial_map.p(),
        JSFunction::get_derived_map(isolate, constructor, new_target)
    );
    let initial_kind: ElementsKind =
        if can_use_type_feedback { site.to_handle_checked().get_elements_kind() } else { initial_map.elements_kind() };
    let mut to_kind: ElementsKind = if holey { get_holey_elements_kind(initial_kind) } else { initial_kind };
    if argv.length() > 1 || (argv.length() == 1 && !is_number(argv.index(0))) {
        to_kind = JSObject::get_transitioned_elements_kind_full_object_slot(
            isolate,
            initial_kind,
            FullObjectSlot::with_ptr_ptr(argv.address_of_arg_at(0)),
            argv.length() as u32,
            EnsureElementsMode::ALLOW_CONVERTED_DOUBLE_ELEMENTS,
        );
    }
    if to_kind != initial_kind {
        // Update the allocation site info to reflect the advice alteration.
        let mut site_handle = <DirectHandle<AllocationSite>>::new();
        if site.to_handle(site_handle.p()) {
            site_handle.set_elements_kind(to_kind);
        }
    }
    // We should allocate with an initial map that reflects the allocation site
    // advice. Therefore we use AllocateJSObjectFromMap instead of passing
    // the constructor.
    initial_map = <DirectHandle<Map>>::from_handle(Map::as_elements_kind(isolate, initial_map, to_kind));
    // If we don't care to track arrays of to_kind ElementsKind, then
    // don't pass the allocation site for them.
    let mut allocation_site = MaybeDirectHandle::<AllocationSite>::new();
    if AllocationSite::should_track(to_kind) {
        allocation_site = site;
    }
    let array = <DirectHandle<JSArray>>::from_handle(cast::<JSArray, JSObject, _, Handle_2<JSArray>>(
        factory.new_js_object_from_map(
            initial_map,
            AllocationType::Young,
            allocation_site,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ),
    ));
    factory.new_js_array_storage_js_array(array, 0, 0, ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS);
    let old_kind = array.get_elements_kind();
    if array_construct_initialize_elements(isolate, array, argv.p()).is_empty() {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut site_handle = <DirectHandle<AllocationSite>>::new();
    if site.to_handle(site_handle.p())
        && (old_kind != array.get_elements_kind() || !can_use_type_feedback || !can_inline_array_constructor)
    {
        // Protect against deopt loops by disabling speculating optimizations in
        // some cases.  If there's no allocation site yet, the optimized code will
        // eventually optimistically try to inline and worst case will deopt and
        // set the allocation site itself, or set the CallIC disable speculation
        // bit.
        site_handle.set_speculation_disabled();
    }
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

pub unsafe fn runtime_normalize_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_normalize_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_normalize_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let array = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    check!(
        !array.has_typed_array_or_rab_gsab_typed_array_elements(),
        c"!array->HasTypedArrayOrRabGsabTypedArrayElements()"
    );
    check!(!is_js_global_proxy_heap_object(array.deref().base), c"!IsJSGlobalProxy(*array)");
    JSObject::normalize_elements(isolate, array);
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

/// GrowArrayElements grows fast kind elements and returns a sentinel Smi if the
/// object was normalized or if the key is negative.
pub unsafe fn runtime_grow_array_elements(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // GrowArrayElements grows fast kind elements and returns a sentinel Smi if the
    // object was normalized or if the key is negative.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_grow_array_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_grow_array_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let kind = object.get_elements_kind();
    check!(is_fast_elements_kind(kind), c"IsFastElementsKind(kind)");
    let value = args.smi_value_at(1);
    if value < 0 {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    let index = value as u32;
    let capacity = *Ptr::to(&mut object.elements().ulength()).value_move();
    if index >= capacity {
        let mut has_grown = false;
        assign_return_failure_on_exception!(
            isolate,
            has_grown.p(),
            object.get_elements_accessor().grow_capacity(isolate, object, index)
        );
        if !has_grown {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
    }
    TaggedObject::from_tagged_impl(object.elements().base.base)
}

/// ES6 22.1.2.2 Array.isArray
pub unsafe fn runtime_array_is_array(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ES6 22.1.2.2 Array.isArray
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_is_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_is_array_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let result = Object::is_array(object);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_is_array(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_array_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(is_js_array(obj)).base.base.base)
}

pub unsafe fn runtime_array_species_constructor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_species_constructor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_species_constructor_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let original_array = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    return_result_or_failure!(isolate, Object::array_species_constructor(isolate, original_array));
}

/// ES7 22.1.3.11 Array.prototype.includes
pub unsafe fn runtime_array_includes_slow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ES7 22.1.3.11 Array.prototype.includes
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_includes_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_includes_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let search_element = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let from_index = args.at::<Object, Handle<Object>>(2);
    // Let O be ? ToObject(this value).
    let mut object = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        object.p(),
        Object::to_object_object_handle(
            isolate,
            Handle::<Object>::with_object_object(args.index(0), isolate),
            Ptr::null()
        )
    );
    // Let len be ? ToLength(? Get(O, "length")).
    let len: isize = if object.map().instance_type() == instance_types::JS_ARRAY_TYPE {
        let mut len32: u32 = 0;
        Object::to_array_length(
            cast::<JSArray, JSReceiver, _, Tagged<JSArray>>(object.deref()).length().base,
            len32.p(),
        );
        // DCHECK(success);
        len32 as isize
    } else {
        let mut len_ = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_4!(
            isolate,
            len_.p(),
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string())
            )
        );
        assign_return_failure_on_exception_4!(isolate, len_.p(), Object::to_length(isolate, len_));
        // DCHECK_EQ(len, Object::number_value(*len));
        rt::f64_to_isize(Object::number_value_object(len_.deref_object()))
    };
    if len == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut index: isize = 0;
    if !is_undefined_object(from_index.deref_object()) {
        let mut start_from = 0.0f64;
        assign_return_failure_on_exception!(isolate, start_from.p(), Object::integer_value_handle(isolate, from_index));
        if start_from >= len as f64 {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        if isfinite_f64(start_from) {
            if start_from < 0.0 {
                index = rt::f64_to_isize(rt::max(start_from + len as f64, 0.0f64));
            } else {
                index = rt::f64_to_isize(start_from);
            }
        }
        rt::dcheck!(index >= 0);
    }
    // If the receiver is not a special receiver type, and the length is a valid
    // element index, perform fast operation tailored to specific ElementsKinds.
    if !is_special_receiver_map(object.map())
        && len <= JSObject::MAX_ELEMENT_COUNT as isize
        && JSObject::prototype_has_no_elements(isolate, cast::<JSObject, JSReceiver, _, _>(object.deref()))
    {
        let obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(object);
        let elements = obj.get_elements_accessor();
        let result = elements.includes_value(isolate, obj, search_element, index as usize, len as usize);
        maybe_return!(
            result,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        return TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base);
    }
    // Otherwise, perform slow lookups for special receiver types.
    while index < len {
        {
            let _iteration_hs = rt::scoped(HandleScope::new(isolate));
            // Let elementK be the result of ? Get(O, ! ToString(k)).
            let mut element_k = DirectHandle::<Object, Handle<Object>>::new();
            {
                let key = PropertyKey::new(isolate, index as f64);
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::from_direct_handle_js_receiver(object),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                assign_return_failure_on_exception_4!(isolate, element_k.p(), Object::get_property(it, false));
            }
            // If same_value_zero(searchElement, elementK) is true, return true.
            if Object::same_value_zero(search_element.deref_object(), element_k.deref_object()) {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base,
                );
            }
        }
        index += 1;
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_array_index_of(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_array_index_of_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_index_of_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _hs = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let search_element = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let from_index = args.at::<Object, Handle<Object>>(2);
    // Let O be ? ToObject(this value).
    let mut object = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        object.p(),
        Object::to_object_object_handle(isolate, args.at::<Object, Handle<Object>>(0), c"Array.prototype.indexOf".p())
    );
    // Let len be ? ToLength(? Get(O, "length")).
    let len: isize = if is_js_array_heap_object(object.deref().base) {
        let mut len32: u32 = 0;
        Object::to_array_length(
            cast::<JSArray, JSReceiver, _, Tagged<JSArray>>(object.deref()).length().base,
            len32.p(),
        );
        // DCHECK(success);
        len32 as isize
    } else {
        let mut len_ = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_4!(
            isolate,
            len_.p(),
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                DirectHandle::from_handle_internalized_string(isolate.factory().length_string())
            )
        );
        assign_return_failure_on_exception_4!(isolate, len_.p(), Object::to_length(isolate, len_));
        // DCHECK_EQ(len, Object::number_value(*len));
        rt::f64_to_isize(Object::number_value_object(len_.deref_object()))
    };
    if len == 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut fp = 0.0f64;
    assign_return_failure_on_exception!(isolate, fp.p(), Object::integer_value_handle(isolate, from_index));
    if fp > len as f64 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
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
    if !is_special_receiver_map(object.map())
        && len <= MAX_UINT32 as isize
        && JSObject::prototype_has_no_elements(isolate, cast::<JSObject, JSReceiver, _, _>(object.deref()))
    {
        let obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(object);
        let elements = obj.get_elements_accessor();
        let result = elements.index_of_value(isolate, obj, search_element, index as u32 as usize, len as u32 as usize);
        maybe_return!(
            result,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        return isolate.factory().new_number_from_int64(result.from_just()).deref().base;
    }
    if V8_FLAGS.fast_api_indexof.to_value() && object.map().has_indexed_interceptor() && len <= MAX_UINT32 as isize {
        let interceptor = <DirectHandle<InterceptorInfo>>::with_object(object.map().get_indexed_interceptor(), isolate);
        if !interceptor.non_masking() && interceptor.has_index_of() {
            rt::object!(
                arguments =
                    PropertyCallbackArguments::construct(isolate, cast::<JSObject, JSReceiver, _, _>(object.deref()))
            );
            let mut actual_length = len as u32;
            let result = arguments.call_indexed_index_of(
                isolate,
                interceptor,
                search_element,
                index as u32,
                actual_length,
                actual_length.p(),
            );
            // An exception was thrown in the interceptor. Propagate.
            return_failure_if_exception_detector!(isolate);
            if result != MAX_UINT32 {
                return isolate.factory().new_number_from_uint_young(result).deref().base;
            }
            // The needle was not found in the indexed interceptor, however,
            // we might still need to keep on searching in case the length value
            // is bigger than the number of elements in the indexed interceptor.
            if len <= actual_length as isize {
                // The interceptor covers the whole range.
                return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
            }
            if JSObject::prototype_has_no_elements(isolate, cast::<JSObject, JSReceiver, _, _>(object.deref())) {
                return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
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
            let mut element_k = DirectHandle::<Object, Handle<Object>>::new();
            let key = PropertyKey::new(isolate, index as f64);
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(object),
                    key,
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            let present = JSReceiver::has_property(it);
            maybe_return!(
                present,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
            );
            if !present.from_just() {
                break 'next;
            }
            assign_return_failure_on_exception_4!(isolate, element_k.p(), Object::get_property(it, false));
            if Object::strict_equals(search_element.deref_object(), element_k.deref_object()) {
                return isolate.factory().new_number_from_int64(index).deref().base;
            }
        }
        index += 1;
    }
    TaggedObject::from_tagged_impl(Smi::from_int(-1).base)
}
