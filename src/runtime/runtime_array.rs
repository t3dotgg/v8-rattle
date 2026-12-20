// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-array.cc

use crate::instance_types;
use crate::include::v8_maybe::Maybe;
use crate::lib::math::isfinite_f64;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, ArgumentsType, MAX_UINT32, NewJSObjectType};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_2, assign_return_failure_on_exception_4, maybe_return,
    return_failure_if_exception_detector, return_result_or_failure,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessorVtable, array_construct_initialize_elements};
use crate::src::objects::elements_kind::{ElementsKind, get_holey_elements_kind, is_fast_elements_kind};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_allocation_site_heap_object, is_js_array, is_js_array_heap_object, is_js_global_proxy_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{EnsureElementsMode, Object, is_special_receiver_map};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn runtime_transition_elements_kind(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_transition_elements_kind_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_transition_elements_kind_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    let to_map = DirectHandle::<Map>::from_handle(args.at::<Map>(1));
    let to_kind = Map::elements_kind(to_map.arrow().arrow().arrow());
    let object_2 = ElementsAccessor::for_kind(to_kind);
    ((**(object_2 as *const *const ElementsAccessorVtable)).transition_elements_kind)(
        object_2,
        isolate,
        rt::same_bytes(object),
        rt::same_bytes(to_map),
    );
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_transition_elements_kind_with_kind(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_transition_elements_kind_with_kind_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_transition_elements_kind_with_kind_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    let to_kind = ElementsKind::elements_kind(args.smi_value_at(1) as u8);
    JSObject::transition_elements_kind(isolate, object, to_kind);
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_new_array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_new_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_array_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc = args.length().wrapping_sub(3);
    // argv points to the arguments constructed by the JavaScript call.
    let mut argv = Arguments::<{ ArgumentsType::JS as i32 }>::new(argc, args.address_of_arg_at(0));
    let constructor = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(argc));
    let new_target = DirectHandle::<JSReceiver>::from_handle(args.at::<JSReceiver>(argc.wrapping_add(1)));
    let type_info = DirectHandle::<HeapObject>::from_handle(args.at::<HeapObject>(argc.wrapping_add(2)));
    let site: MaybeDirectHandle<AllocationSite> = if is_allocation_site_heap_object(type_info.deref_heap_object()) {
        MaybeDirectHandle::<AllocationSite>::from_direct_handle(cast::<
            DirectHandle<HeapObject>,
            DirectHandle<AllocationSite>,
            AllocationSite,
            HeapObject,
        >(type_info))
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
        // Keep in sync with: `array_construct_initialize_elements`.
        let arg0 = DirectHandle::<Object>::from_handle(argv.at::<Object>(0));
        if is_number(arg0.deref_object()) {
            let mut length: u32 = 0;
            if !Object::to_array_length(arg0.deref_object(), &raw mut length) {
                // The array is a dictionary in this case.
                can_use_type_feedback = false;
            } else if JSArray::set_length_would_normalize_heap(Isolate::heap(isolate), length) {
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
    let mut initial_map = DirectHandle::<Map>::new();
    assign_return_failure_on_exception_2!(
        &raw mut initial_map,
        JSFunction::get_derived_map(isolate, constructor, new_target),
        isolate
    );
    let initial_kind: ElementsKind = if can_use_type_feedback {
        AllocationSite::get_elements_kind(site.to_handle_checked().arrow().arrow().arrow())
    } else {
        Map::elements_kind(initial_map.arrow().arrow().arrow())
    };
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
        let mut site_handle = DirectHandle::<AllocationSite>::new();
        if site.to_handle(&raw mut site_handle) {
            AllocationSite::set_elements_kind(site_handle.arrow().arrow().arrow(), to_kind);
        }
    }
    // We should allocate with an initial map that reflects the allocation site
    // advice. Therefore we use AllocateJSObjectFromMap instead of passing
    // the constructor.
    initial_map = DirectHandle::<Map>::from_handle(Map::as_elements_kind(isolate, initial_map, to_kind));
    // If we don't care to track arrays of to_kind ElementsKind, then
    // don't pass the allocation site for them.
    let mut allocation_site = MaybeDirectHandle::<AllocationSite>::new();
    if AllocationSite::should_track(to_kind) {
        allocation_site = site;
    }
    let array = DirectHandle::<JSArray>::from_handle(cast::<Handle<JSObject>, Handle<JSArray>, JSArray, JSObject>(
        Factory::new_js_object_from_map(
            factory,
            initial_map,
            AllocationType::Young,
            allocation_site,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ),
    ));
    Factory::new_js_array_storage_js_array(
        factory,
        array,
        0,
        0,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
    );
    let old_kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
    if array_construct_initialize_elements(isolate, array, &raw mut argv).is_empty() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut site_handle = DirectHandle::<AllocationSite>::new();
    if site.to_handle(&raw mut site_handle)
        && (old_kind != JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject)
            || !can_use_type_feedback
            || !can_inline_array_constructor)
    {
        // Protect against deopt loops by disabling speculating optimizations in
        // some cases.  If there's no allocation site yet, the optimized code will
        // eventually optimistically try to inline and worst case will deopt and
        // set the allocation site itself, or set the CallIC disable speculation
        // bit.
        AllocationSite::set_speculation_disabled(site_handle.arrow().arrow().arrow());
    }
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

pub unsafe fn runtime_normalize_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_normalize_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_normalize_elements_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    check!(
        !JSObject::has_typed_array_or_rab_gsab_typed_array_elements(array.arrow().arrow().arrow()),
        c"!array->HasTypedArrayOrRabGsabTypedArrayElements()"
    );
    check!(!is_js_global_proxy_heap_object(array.deref().base), c"!IsJSGlobalProxy(*array)");
    JSObject::normalize_elements(isolate, array);
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

/// GrowArrayElements grows fast kind elements and returns a sentinel Smi if the
/// object was normalized or if the key is negative.
pub unsafe fn runtime_grow_array_elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // GrowArrayElements grows fast kind elements and returns a sentinel Smi if the
    // object was normalized or if the key is negative.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_grow_array_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_grow_array_elements_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    let kind = JSObject::get_elements_kind(object.arrow().arrow().arrow());
    check!(is_fast_elements_kind(kind), c"IsFastElementsKind(kind)");
    let value = args.smi_value_at(1);
    if value < 0 {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    let index = value as u32;
    let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        JSObject::elements(object.arrow().arrow().arrow()).arrow(),
    ));
    if index >= capacity {
        let mut has_grown = false;
        let object_2 = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
        if !Maybe::<bool>::to(
            &((**(object_2 as *const *const ElementsAccessorVtable)).grow_capacity)(
                object_2,
                isolate,
                rt::same_bytes(object),
                index,
            ),
            &raw mut has_grown,
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        if !has_grown {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
    }
    TaggedObject::from_tagged_impl(JSObject::elements(object.arrow().arrow().arrow()).base.base)
}

/// ES6 22.1.2.2 Array.isArray
pub unsafe fn runtime_array_is_array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 22.1.2.2 Array.isArray
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_is_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_is_array_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let result = Object::is_array(object);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_is_array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_array_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(is_js_array(obj)).base.base.base)
}

pub unsafe fn runtime_array_species_constructor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_species_constructor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_species_constructor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let original_array = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    return_result_or_failure!(Object::array_species_constructor(isolate, original_array), isolate);
}

/// ES7 22.1.3.11 Array.prototype.includes
pub unsafe fn runtime_array_includes_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES7 22.1.3.11 Array.prototype.includes
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_includes_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_includes_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let search_element = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let from_index = args.at::<Object>(2);
    // Let O be ? ToObject(this value).
    let mut object = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut object,
        Object::to_object_object_handle(
            isolate,
            Handle::<Object>::with_object_object(args.index(0), isolate),
            std::ptr::null::<i8>()
        ),
        isolate
    );
    // Let len be ? ToLength(? Get(O, "length")).
    let len: isize = if Map::instance_type(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
        == instance_types::JS_ARRAY_TYPE
    {
        let mut len32: u32 = 0;
        Object::to_array_length(
            JSArray::length(cast::<Tagged<JSReceiver>, Tagged<JSArray>, JSArray, JSReceiver>(object.deref()).arrow())
                .base,
            &raw mut len32,
        );
        len32 as isize
    } else {
        let mut len_ = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(
            &raw mut len_,
            Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            ),
            isolate
        );
        assign_return_failure_on_exception_2!(&raw mut len_, Object::to_length(isolate, len_), isolate);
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
        assign_return_failure_on_exception_4!(
            &raw mut start_from,
            Object::integer_value_handle(isolate, from_index),
            isolate
        );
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
    }
    // If the receiver is not a special receiver type, and the length is a valid
    // element index, perform fast operation tailored to specific ElementsKinds.
    if !is_special_receiver_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject))
        && len <= JSObject::MAX_ELEMENT_COUNT as isize
        && JSObject::prototype_has_no_elements(
            isolate,
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(object.deref()),
        )
    {
        let obj = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(object);
        let elements = JSObject::get_elements_accessor(obj.arrow().arrow().arrow());
        let result: Maybe<bool> = ((**(elements as *const *const ElementsAccessorVtable)).includes_value)(
            elements,
            isolate,
            rt::same_bytes(obj),
            rt::same_bytes(search_element),
            index as usize,
            len as usize,
        );
        maybe_return!(
            result,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::to_boolean(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Maybe::<bool>::from_just(&raw const result),
            )
            .deref()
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
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                assign_return_failure_on_exception_2!(&raw mut element_k, Object::get_property(it, false), isolate);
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

pub unsafe fn runtime_array_index_of(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_array_index_of_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_array_index_of_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _hs = rt::scoped(HandleScope::new(isolate));
    let search_element = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let from_index = args.at::<Object>(2);
    // Let O be ? ToObject(this value).
    let mut object = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut object,
        Object::to_object_object_handle(isolate, args.at::<Object>(0), c"Array.prototype.indexOf".as_ptr()),
        isolate
    );
    // Let len be ? ToLength(? Get(O, "length")).
    let len: isize = if is_js_array_heap_object(object.deref().base) {
        let mut len32: u32 = 0;
        Object::to_array_length(
            JSArray::length(cast::<Tagged<JSReceiver>, Tagged<JSArray>, JSArray, JSReceiver>(object.deref()).arrow())
                .base,
            &raw mut len32,
        );
        len32 as isize
    } else {
        let mut len_ = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(
            &raw mut len_,
            Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            ),
            isolate
        );
        assign_return_failure_on_exception_2!(&raw mut len_, Object::to_length(isolate, len_), isolate);
        rt::f64_to_isize(Object::number_value_object(len_.deref_object()))
    };
    if len == 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    // Let n be ? ToInteger(fromIndex). (If fromIndex is undefined, this step
    // produces the value 0.)
    let mut fp = 0.0f64;
    assign_return_failure_on_exception_4!(&raw mut fp, Object::integer_value_handle(isolate, from_index), isolate);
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
    if !is_special_receiver_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject))
        && len <= MAX_UINT32 as isize
        && JSObject::prototype_has_no_elements(
            isolate,
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(object.deref()),
        )
    {
        let obj = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(object);
        let elements = JSObject::get_elements_accessor(obj.arrow().arrow().arrow());
        let result: Maybe<isize> = ((**(elements as *const *const ElementsAccessorVtable)).index_of_value)(
            elements,
            isolate,
            rt::same_bytes(obj),
            rt::same_bytes(search_element),
            index as u32 as usize,
            len as u32 as usize,
        );
        maybe_return!(
            result,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        return FactoryBase::<Factory>::new_number_from_int64::<Isolate, { AllocationType::Young as u8 }>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<isize>::from_just(&raw const result),
        )
        .deref_3()
        .base;
    }
    if (*V8_FLAGS.p()).fast_api_indexof.to_bool()
        && Map::has_indexed_interceptor(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
        && len <= MAX_UINT32 as isize
    {
        let interceptor = DirectHandle::<InterceptorInfo>::with_object(
            Map::get_indexed_interceptor(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
            isolate,
        );
        if !InterceptorInfo::non_masking(interceptor.arrow().arrow().arrow())
            && InterceptorInfo::has_index_of(interceptor.arrow().arrow().arrow())
        {
            rt::object!(
                arguments = PropertyCallbackArguments::construct(
                    isolate,
                    cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(object.deref())
                )
            );
            let mut actual_length = len as u32;
            let result = PropertyCallbackArguments::call_indexed_index_of(
                arguments,
                isolate,
                interceptor,
                search_element,
                index as u32,
                actual_length,
                &raw mut actual_length,
            );
            // An exception was thrown in the interceptor. Propagate.
            return_failure_if_exception_detector!(isolate);
            if result != MAX_UINT32 {
                return FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    result,
                )
                .deref_3()
                .base;
            }
            // The needle was not found in the indexed interceptor, however,
            // we might still need to keep on searching in case the length value
            // is bigger than the number of elements in the indexed interceptor.
            if len <= actual_length as isize {
                // The interceptor covers the whole range.
                return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
            }
            if JSObject::prototype_has_no_elements(
                isolate,
                cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(object.deref()),
            ) {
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
            let mut element_k = DirectHandle::<Object>::new();
            {
                let key = PropertyKey::new(isolate, index as f64);
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                let present = JSReceiver::has_property(it);
                maybe_return!(
                    present,
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                );
                if !Maybe::<bool>::from_just(&raw const present) {
                    break 'next;
                }
                assign_return_failure_on_exception_2!(&raw mut element_k, Object::get_property(it, false), isolate);
                if Object::strict_equals(search_element.deref_object(), element_k.deref_object()) {
                    return FactoryBase::<Factory>::new_number_from_int64::<Isolate, { AllocationType::Young as u8 }>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        index,
                    )
                    .deref_3()
                    .base;
                }
            }
        }
        index += 1;
    }
    TaggedObject::from_tagged_impl(Smi::from_int(-1).base)
}
