// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array.cc

use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_copy, nothing};
use crate::include::v8_object::SideEffectType;
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::math::abs_f64;
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{check, unimplemented, unreachable};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    AllocationSiteUpdateMode, AllocationType, ArgumentsType, LanguageMode, MAX_SAFE_INTEGER, MAX_UINT32,
    MinimumCapacity, RELEASE_STORE, ShouldThrow, StoreOrigin, WhereToStart,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::ChangeValueScope;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_4, assign_return_failure_on_exception_5, maybe_return, maybe_return_null,
    return_on_exception, throw_new_error, throw_new_error_return_failure,
};
use crate::src::execution::protectors::Protectors;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleJSReceiverFixedArray, Handle, HandleScope, Handle_2, direct_handle, direct_handle_tagged,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast, try_cast_direct_handle};
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements::ElementsAccessor;
use crate::src::objects::elements_kind::{
    ElementsKind, get_more_general_elements_kind, get_packed_elements_kind, is_any_nonextensible_elements_kind,
    is_double_elements_kind, is_fast_elements_kind, is_more_general_elements_kind_transition, is_object_elements_kind,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, MAX_LENGTH};
use crate::src::objects::hash_table::{HashTable, MAX_CAPACITY};
use crate::src::objects::heap_object::{
    CastTraitsMap, is_fixed_array_heap_object, is_heap_number, is_js_array, is_js_array_heap_object,
    is_js_object_heap_object, is_js_typed_array_heap_object,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsJSArray, CastTraitsJSReceiver, Object, WriteBarrierMode, is_custom_elements_receiver_map,
};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::property_details::{ALL_PROPERTIES, PropertyCellType, PropertyDetails};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, JSPrototype, Number, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::elements_kind::is_dictionary_elements_kind, src::objects::heap_object::is_context_heap_object,
    src::objects::objects::is_constructor,
};

#[inline]
pub unsafe fn is_js_array_fast_element_moving_allowed(isolate: Ptr<Isolate>, receiver: Tagged<JSArray>) -> bool {
    let context = *Ptr::to(&mut receiver.get_creation_context()).value_move();
    let map = receiver.map();
    if map.prototype().base.base.eq(context.initial_array_prototype().base.base)
        && Protectors::is_no_elements_intact(isolate)
    {
        return true;
    }
    JSObject::prototype_has_no_elements(isolate, Tagged::from_tagged(receiver))
}

#[inline]
pub unsafe fn has_simple_elements(current: Tagged<JSObject>) -> bool {
    !is_custom_elements_receiver_map(current.map()) && !current.get_elements_accessor().has_accessors(current)
}

#[inline]
pub unsafe fn has_only_simple_receiver_elements(isolate: Ptr<Isolate>, receiver: Tagged<JSObject>) -> bool {
    // Check that we have no accessors on the receiver's elements.
    if !has_simple_elements(receiver) {
        return false;
    }
    JSObject::prototype_has_no_elements(isolate, receiver)
}

#[inline]
pub unsafe fn has_only_simple_elements(isolate: Ptr<Isolate>, receiver: Tagged<JSReceiver>) -> bool {
    rt::local!(
        iter = PrototypeIterator::construct_tagged(
            isolate,
            receiver,
            WhereToStart::StartAtReceiver,
            WhereToEnd::END_AT_NULL
        )
    );
    while !iter.is_at_end() {
        if !is_js_object_heap_object(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base) {
            return false;
        }
        let current = iter.get_current::<JSObject, Tagged<JSObject>>();
        if !has_simple_elements(current) {
            return false;
        }
        iter.advance();
    }
    true
}

/// This method may transition the elements kind of the JSArray once, to make
/// sure that all elements provided as arguments in the specified range can be
/// added without further elements kinds transitions.
pub unsafe fn match_array_elements_kind_to_arguments(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    args: Ptr<BuiltinArguments>,
    first_arg_index: i32,
    num_arguments: i32,
) {
    let args_length = args.length();
    if first_arg_index >= args_length {
        return;
    }
    let origin_kind = array.get_elements_kind();
    // We do not need to transition for PACKED/HOLEY_ELEMENTS.
    if is_object_elements_kind(origin_kind) {
        return;
    }
    let mut target_kind = origin_kind;
    let last_arg_index = first_arg_index.wrapping_add(num_arguments).min(args_length);
    for i in first_arg_index..last_arg_index {
        let arg = args.index(i);
        if is_heap_object(arg) {
            if is_heap_number(arg) {
                target_kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
            } else {
                target_kind = ElementsKind::PACKED_ELEMENTS;
                break;
            }
        }
    }
    if target_kind != origin_kind {
        // Use a short-lived HandleScope to avoid creating several copies of the
        // elements handle which would cause issues when left-trimming later-on.
        let _scope = rt::scoped(HandleScope::new(isolate));
        JSObject::transition_elements_kind(isolate, DirectHandle::from_direct_handle_js_array(array), target_kind);
    }
}

/// Checks if the receiver is a JSArray with fast elements that are mutable.
/// This is enough for deleting elements, but not enough for adding them (cf.
/// is_js_array_with_addable_fast_elements). Returns |false| if not applicable.
#[inline(always)]
pub unsafe fn is_js_array_with_extensible_fast_elements(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<Object, Handle<Object>>,
    elements_kind: Ptr<ElementsKind>,
    array: Ptr<DirectHandle<JSArray>>,
) -> bool {
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSArray>,
        CastTraitsJSArray,
        CastTraitsJSArray,
        (),
        _,
        _,
    >(receiver, array)
    {
        return false;
    }
    *elements_kind.m() = array.get_elements_kind();
    if is_fast_elements_kind(*elements_kind) {
        rt::dcheck!(!is_dictionary_elements_kind(*elements_kind));
        // DCHECK((*array)->map()->is_extensible());
        return true;
    }
    false
}

/// Checks if the receiver is a JSArray with fast elements which can add new
/// elements. Returns |false| if not applicable.
#[inline]
pub unsafe fn is_js_array_with_addable_fast_elements(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<Object, Handle<Object>>,
    kind: Ptr<ElementsKind>,
    array: Ptr<DirectHandle<JSArray>>,
) -> bool {
    if !is_js_array_with_extensible_fast_elements(isolate, receiver, kind, array) {
        return false;
    }
    // If there may be elements accessors in the prototype chain, the fast path
    // cannot be used if there arguments to add to the array.
    if !is_js_array_fast_element_moving_allowed(isolate, (*array).deref()) {
        return false;
    }
    // Adding elements to the array prototype would break code that makes sure
    // it has no elements. Handle that elsewhere.
    if isolate.is_initial_array_prototype((*array).deref()) {
        return false;
    }
    true
}

/// If |index| is Undefined, returns init_if_undefined.
/// If |index| is negative, returns length + index.
/// If |index| is positive, returns index.
/// Returned value is guaranteed to be in the interval of [0, length].
pub unsafe fn get_relative_index(
    isolate: Ptr<Isolate>,
    length: usize,
    index: DirectHandle<Object, Handle<Object>>,
    init_if_undefined: usize,
) -> Maybe<usize> {
    let mut relative_index = init_if_undefined as isize;
    if !is_undefined_object(index.deref_object()) {
        let mut provided_relative_index = 0.0f64;
        if !Object::integer_value_direct_handle(isolate, index).to(provided_relative_index.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<usize>::from_null_maybe_type_usize(NULL_MAYBE);
        }
        if abs_f64(provided_relative_index) > length as f64 {
            return just(if provided_relative_index < 0.0 { 0 } else { length });
        }
        relative_index = rt::f64_to_isize(provided_relative_index);
    }
    if relative_index < 0 {
        return just((length as isize).wrapping_add(relative_index).max(0) as usize);
    }
    just_copy((relative_index as usize).min(length))
}

/// Returns "length", has "fast-path" for JSArrays.
pub unsafe fn get_length_property(isolate: Ptr<Isolate>, receiver: DirectHandle<JSReceiver>) -> Maybe<usize> {
    if is_js_array_heap_object(receiver.deref().base) {
        let array = cast::<JSArray, JSReceiver, _, DirectHandle<JSArray>>(receiver);
        let mut length: u32 = 0;
        check!(
            Object::to_array_length(array.length().base, length.p()),
            c"Object::ToArrayLength(array->length(), &length)"
        );
        rt::dcheck!(0 <= length && length as f64 <= MAX_SAFE_INTEGER);
        return just(length as usize);
    }
    let mut raw_length_number = DirectHandle::<Object, Handle<Object>>::new();
    if !Object::get_length_from_array_like(isolate, receiver).to_direct_handle_ptr(raw_length_number.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<usize>::from_null_maybe_type_usize(NULL_MAYBE);
    }
    just::<usize>(rt::f64_to_usize(Object::number_value_object(raw_length_number.deref_object())))
}

/// Set "length" property, has "fast-path" for JSArrays.
/// Returns Nothing if something went wrong.
pub unsafe fn set_length_property(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    length: usize,
) -> MaybeDirectHandle<Object> {
    if is_js_array_heap_object(receiver.deref().base) {
        let array = cast::<JSArray, JSReceiver, _, DirectHandle<JSArray>>(receiver);
        if !JSArray::has_read_only_length(array) {
            rt::dcheck!(length <= MAX_UINT32 as usize);
            maybe_return_null!(JSArray::set_length_isolate(isolate, array, length as u32));
            return MaybeDirectHandle::<Object>::from_direct_handle_js_receiver(receiver);
        }
    }
    MaybeDirectHandle::from_maybe_handle(Object::set_property_isolate(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(receiver),
        DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
        DirectHandle::from_handle_number(isolate.factory().new_number_young(length as f64)),
        StoreOrigin::MaybeKeyed,
        just(ShouldThrow::ThrowOnError),
    ))
}

pub unsafe fn generic_array_fill(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    value: DirectHandle<Object, Handle<Object>>,
    start: f64,
    end: f64,
) -> TaggedObject {
    // 7. Repeat, while k < final.
    let mut k = start;
    let mut should_exit = !(k < end);
    let mut for_with_handle_limit = k + 1024.0;
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            while k < end
                && (k < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                // a. Let Pk be ! ToString(k).
                let key = PropertyKey::new(isolate, k);
                // b. Perform ? Set(O, Pk, value, true).
                if Object::set_property_or_element(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    key,
                    value,
                    just(ShouldThrow::ThrowOnError),
                    StoreOrigin::MaybeKeyed,
                )
                .is_empty()
                {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
                // c. Increase k by 1.
                k += 1.0;
            }
        }
        for_with_handle_limit += 1024.0;
    }
    // 8. Return O.
    TaggedObject::from_tagged_impl(receiver.deref().base.base)
}

/// Get a map which replaces the elements kind of an array. Unlike
/// `JSObject::get_elements_transition_map`, this is allowed to go backwards in the
/// ElementsKinds manifold, and may return a map which doesn't match the current
/// elements array. The caller must handle the elements array, potentially
/// reallocating if the FixedArray type doesn't match, and fill a valid value.
pub unsafe fn get_replaced_elements_kinds_map(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    origin_kind: ElementsKind,
    target_kind: ElementsKind,
) -> MaybeDirectHandle<Map> {
    let map = array.map();
    // Fast check for JSArrays without properties.
    let native_context = <Tagged<Context>>::from_tagged(map.map().native_context());
    if native_context.get_initial_js_array_map(origin_kind).base.base.eq(map.base.base) {
        let maybe_target_map = native_context.get_no_cell(Context::array_map_index(target_kind));
        let mut target_map = <Tagged<Map>>::new();
        if try_cast::<Map, Object, _, _, CastTraitsImpl<Map>, CastTraitsMap, (), _, CastTraitsMap, (), _, _, _, _>(
            maybe_target_map,
            target_map.p(),
        ) {
            map.notify_leaf_map_layout_change(isolate);
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Map, _, Handle_2<Map>>(
                target_map, isolate,
            ));
        }
    }
    // Ideally here we would reconfigure the map to an earlier ElementsKind with:
    // ```
    // MapUpdater{isolate, direct_handle(map, isolate)}
    //     .reconfigure_elements_kind(target_kind);
    // ```
    // However, this currently treats this as an invalid ElementsKind transition,
    // and normalizes the map.
    // TODO(leszeks): Handle this case.
    MaybeDirectHandle::new()
}

pub unsafe fn try_fast_array_fill(
    isolate: Ptr<Isolate>,
    args: Ptr<BuiltinArguments>,
    receiver: DirectHandle<JSReceiver>,
    value: DirectHandle<Object, Handle<Object>>,
    start_index: usize,
    end_index: usize,
) -> bool {
    // If indices are too large, use generic path since they are stored as
    // properties, not in the element backing store.
    if end_index > MAX_UINT32 as usize {
        return false;
    }
    if !is_js_object_heap_object(receiver.deref().base) {
        return false;
    }
    let mut array = <DirectHandle<JSArray>>::new();
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if !is_js_array_with_addable_fast_elements(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(receiver),
        kind.p(),
        array.p(),
    ) {
        return false;
    }
    rt::dcheck!(start_index <= MAX_UINT32 as usize);
    rt::dcheck!(end_index <= MAX_UINT32 as usize);
    rt::dcheck!(start_index < end_index);
    let start = start_index as u32;
    let end = end_index as u32;
    // The end index should be truncated to the array length in the argument
    // resolution part of Array.p.fill, which means it should be within the
    // FixedArray max length since we know the array has fast elements (and that
    // both FixedArray and FixedDoubleArray have the same max length).
    //
    // However, it _can_ be larger than the _current_ array length, because
    // of side-effects in Array.p.fill argument resolution (`to_integer` on `start`
    // and `end`, see: https://tc39.es/ecma262/#sec-array.prototype.fill). In
    // particular, those could have transitioned a dictionary-elements array back
    // to fast elements, by adding enough data element properties to make it dense
    // (an easy way to do this is another call to Array.p.fill).
    const { assert!(FixedArray::MAX_LENGTH == MAX_LENGTH) };
    if end > FixedArray::MAX_LENGTH {
        return false;
    }
    // The same side-effects can also have shrunk the length below |end| and made
    // it read-only. The spec algorithm's Set would then throw at the first index
    // past the length; leave that to the generic path.
    if JSArray::would_change_read_only_length(array, end.wrapping_sub(1)) {
        return false;
    }
    // Need to ensure that the fill value can be contained in the array.
    let origin_kind = array.get_elements_kind();
    let mut target_kind = Object::optimal_elements_kind(value.deref_object());
    if target_kind != origin_kind {
        // Use a short-lived HandleScope to avoid creating several copies of the
        // elements handle which would cause issues when left-trimming later-on.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let is_replacing_all_elements = start == 0 && end as f64 == Object::number_value(array.length());
        let mut did_transition_map = false;
        if is_replacing_all_elements {
            // For the case where we are replacing all elements, we can migrate the
            // map backwards in the elements kind chain and ignore the current
            // contents of the elements array.
            let mut new_map = <DirectHandle<Map>>::new();
            if get_replaced_elements_kinds_map(isolate, array, origin_kind, target_kind).to_handle(new_map.p()) {
                let mut elements = <DirectHandle<FixedArrayBase>>::with_object(array.elements(), isolate);
                if is_double_elements_kind(origin_kind) != is_double_elements_kind(target_kind)
                    || elements.is_cow_array()
                {
                    // Reallocate the elements if doubleness doesn't match or the array is
                    // copy-on-write.
                    if is_double_elements_kind(target_kind) {
                        elements = <DirectHandle<FixedArrayBase>>::from_handle(
                            isolate.factory().new_fixed_double_array(end, AllocationType::Young),
                        );
                    } else {
                        elements = <DirectHandle<FixedArrayBase>>::from_direct_handle_fixed_array(
                            isolate.factory().new_fixed_array_with_zeroes::<Isolate>(end, AllocationType::Young),
                        );
                    }
                }
                JSObject::set_map_and_elements(
                    isolate,
                    DirectHandle::from_direct_handle_js_array(array),
                    new_map,
                    elements,
                );
                if is_more_general_elements_kind_transition(origin_kind, target_kind) {
                    // Transition through the allocation site as well if present, but
                    // only if this is a forward transition.
                    JSObject::update_allocation_site::<{ AllocationSiteUpdateMode::Update as i32 }>(
                        isolate,
                        DirectHandle::from_direct_handle_js_array(array),
                        target_kind,
                    );
                }
                did_transition_map = true;
            }
        }
        if !did_transition_map {
            target_kind = get_more_general_elements_kind(origin_kind, target_kind);
            JSObject::transition_elements_kind(isolate, DirectHandle::from_direct_handle_js_array(array), target_kind);
        }
    }
    let accessor = array.get_elements_accessor();
    accessor
        .fill(isolate, DirectHandle::from_direct_handle_js_array(array), value, start as usize, end as usize)
        .check();
    // It's possible the JSArray's 'length' property was assigned to after the
    // length was loaded due to user code during argument coercion of the start
    // and end parameters. The spec algorithm does a Set, meaning the length would
    // grow as needed during the fill.
    //
    // ElementAccessor::Fill is able to grow the backing store as needed, but we
    // need to ensure the JSArray's length is correctly set in case the user
    // assigned a smaller value.
    if Object::number_value(array.length()) < end as f64 {
        check!(
            Ptr::to(&mut accessor.set_length(isolate, array, end)).from_just_move(),
            c"accessor->SetLength(isolate, array, end).FromJust()"
        );
    }
    true
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.fill
    pub unsafe fn ArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-array.prototype.fill
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_prototype_fill(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_prototype_fill(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        receiver.p(),
        Object::to_object_js_any_handle(isolate, args.receiver(), Ptr::null())
    );
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    assign_return_failure_on_exception!(isolate, length.p(), get_length_property(isolate, receiver));
    // 3. Let relativeStart be ? ToInteger(start).
    // 4. If relativeStart < 0, let k be max((len + relativeStart), 0);
    //    else let k be min(relativeStart, len).
    let start = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut start_index: usize = 0;
    assign_return_failure_on_exception!(isolate, start_index.p(), get_relative_index(isolate, length, start, 0));
    // 5. If end is undefined, let relativeEnd be len;
    //    else let relativeEnd be ? ToInteger(end).
    // 6. If relativeEnd < 0, let final be max((len + relativeEnd), 0);
    //    else let final be min(relativeEnd, len).
    let end = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 3));
    let mut end_index: usize = 0;
    assign_return_failure_on_exception!(isolate, end_index.p(), get_relative_index(isolate, length, end, length));
    if start_index >= end_index {
        return TaggedObject::from_tagged_impl(receiver.deref().base.base);
    }
    // Ensure indexes are within array bounds
    rt::dcheck!(0 <= start_index);
    rt::dcheck!(start_index <= end_index);
    rt::dcheck!(end_index <= length);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if try_fast_array_fill(isolate, args.p(), receiver, value, start_index, end_index) {
        return TaggedObject::from_tagged_impl(receiver.deref().base.base);
    }
    // We have observed `new Array(2**32-1).fill(0)` as a means to cause
    // intentional crashes. Annotate that situation for filtering.
    if length == SUSPICIOUS_LENGTH
        && is_js_array_heap_object(receiver.deref().base)
        && start_index == 0
        && end_index == length
    {
        if isolate.has_crash_key_string_callbacks() {
            let _guard = rt::scoped(MutexGuard::new(CRASH_KEY_MUTEX.p().pointer::<8>()));
            if CRASH_KEY_GUARD.begin() {
                *CRASH_KEY.p().m() =
                    isolate.allocate_crash_key_string(c"v8-oom-looks-intentional".p(), CrashKeySize::Size32);
                CRASH_KEY_GUARD.end();
            }
            isolate.set_crash_key_string(*CRASH_KEY.p(), string_view::of(c"true"));
        }
    }
    generic_array_fill(isolate, receiver, value, start_index as f64, end_index as f64)
}

/// We have observed `new Array(2**32-1).fill(0)` as a means to cause
/// intentional crashes. Annotate that situation for filtering.
pub const SUSPICIOUS_LENGTH: usize = MAX_UINT32 as usize;

pub static CRASH_KEY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static CRASH_KEY: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

pub static CRASH_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn common_array_push(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    total_args: u32,
    element_provider: impl Fn(u32) -> Handle<Object> + Copy,
) -> TaggedObject {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_5!(
        isolate,
        raw_length_number.p(),
        Object::get_length_from_array_like(isolate, receiver)
    );
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    // (Handled by caller)

    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::number_value_object(raw_length_number.deref_object());
    if total_args as f64 > MAX_SAFE_INTEGER - length {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_number(
                MessageTemplate::PushPastSafeLength,
                isolate.factory().new_number_from_int(total_args as i32),
                raw_length_number
            )
        );
    }
    // 6. Repeat, while args is not empty.
    // Use an outer loop to not waste too much time on creating HandleScopes.
    let mut offset: u32 = 0;
    while offset < total_args {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        offset = offset.wrapping_add(100);
        let mut i = offset.wrapping_sub(100);
        while i < offset && i < total_args {
            // a. Remove the first element from args and let E be the value of the
            //    element.
            let element = DirectHandle::<Object, Handle<Object>>::from_handle(element_provider(i));
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::MAX_ELEMENT_INDEX as f64 {
                if Object::set_element(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    rt::f64_to_u32(length),
                    element,
                    ShouldThrow::ThrowOnError,
                )
                .is_empty()
                {
                    // DCHECK((isolate)->has_exception());
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::from_direct_handle_js_receiver(receiver),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return!(
                    Object::set_property(it, element, StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError)),
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                );
            }
            // c. Let len be len+1.
            length += 1.0;
            i += 1;
        }
    }
    // 7. Perform ? Set(O, "length", len, true).
    let final_length =
        DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(length));
    if Object::set_property_isolate(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(receiver),
        DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
        final_length,
        StoreOrigin::MaybeKeyed,
        just(ShouldThrow::ThrowOnError),
    )
    .is_empty()
    {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 8. Return len.
    final_length.deref_object()
}

pub unsafe fn common_array_push_2(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    total_args: u32,
    element_provider: impl Fn(u32) -> DirectHandle<Object, Handle<Object>> + Copy,
) -> TaggedObject {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_5!(
        isolate,
        raw_length_number.p(),
        Object::get_length_from_array_like(isolate, receiver)
    );
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    // (Handled by caller)

    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::number_value_object(raw_length_number.deref_object());
    if total_args as f64 > MAX_SAFE_INTEGER - length {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_number(
                MessageTemplate::PushPastSafeLength,
                isolate.factory().new_number_from_int(total_args as i32),
                raw_length_number
            )
        );
    }
    // 6. Repeat, while args is not empty.
    // Use an outer loop to not waste too much time on creating HandleScopes.
    let mut offset: u32 = 0;
    while offset < total_args {
        let _loop_scope = rt::scoped(HandleScope::new(isolate));
        offset = offset.wrapping_add(100);
        let mut i = offset.wrapping_sub(100);
        while i < offset && i < total_args {
            // a. Remove the first element from args and let E be the value of the
            //    element.
            let element: DirectHandle<Object, Handle<Object>> = element_provider(i);
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::MAX_ELEMENT_INDEX as f64 {
                if Object::set_element(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    rt::f64_to_u32(length),
                    element,
                    ShouldThrow::ThrowOnError,
                )
                .is_empty()
                {
                    // DCHECK((isolate)->has_exception());
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::from_direct_handle_js_receiver(receiver),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return!(
                    Object::set_property(it, element, StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError)),
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                );
            }
            // c. Let len be len+1.
            length += 1.0;
            i += 1;
        }
    }
    // 7. Perform ? Set(O, "length", len, true).
    let final_length =
        DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(length));
    if Object::set_property_isolate(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(receiver),
        DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
        final_length,
        StoreOrigin::MaybeKeyed,
        just(ShouldThrow::ThrowOnError),
    )
    .is_empty()
    {
        // DCHECK((isolate)->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 8. Return len.
    final_length.deref_object()
}

pub unsafe fn generic_array_push(isolate: Ptr<Isolate>, args: Ptr<BuiltinArguments>) -> TaggedObject {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        receiver.p(),
        Object::to_object_js_any_handle(isolate, args.receiver(), Ptr::null())
    );
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    let arg_count = args.length().wrapping_sub(1);
    let element_provider = move |i: u32| args.at::<Handle<Object>>(i.wrapping_add(1) as i32);
    common_array_push(isolate, receiver, arg_count as u32, element_provider)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.push
    pub unsafe fn ArrayPush(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-array.prototype.push
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_push(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_push(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args.receiver());
    let mut array = <DirectHandle<JSArray>>::new();
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if !is_js_array_with_addable_fast_elements(isolate, receiver, kind.p(), array.p()) {
        return generic_array_push(isolate, args.p());
    }
    let has_read_only_length = JSArray::has_read_only_length(array);
    if has_read_only_length {
        return generic_array_push(isolate, args.p());
    }
    // Fast Elements Path
    let to_add = args.length().wrapping_sub(1);
    if to_add == 0 {
        let len: u32 = rt::f64_to_u32(Object::number_value(array.length()));
        return isolate.factory().new_number_from_uint_young(len).deref().base;
    }
    // Currently fixed arrays cannot grow too big, so we should never hit this.
    // DCHECK_LE(to_add, Smi::MAX_VALUE - Smi::to_int(array->length()));
    // Need to ensure that the values to be pushed can be contained in the array.
    match_array_elements_kind_to_arguments(isolate, array, args.p(), 1, args.length().wrapping_sub(1));
    let accessor = array.get_elements_accessor();
    let mut new_length: u32 = 0;
    assign_return_failure_on_exception!(
        isolate,
        new_length.p(),
        accessor.push(isolate, array, args.p(), to_add as u32)
    );
    isolate.factory().new_number_from_uint_young(new_length).deref().base
}

pub unsafe fn generic_array_push_vararg(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    merged_args: DirectHandle<FixedArray>,
) -> TaggedObject {
    let total_args = *Ptr::to(&mut merged_args.length()).value_move();
    let element_provider = move |i: u32| -> DirectHandle<Object, Handle<Object>> {
        let element = DirectHandle::<Object, Handle<Object>>::with_object_object(merged_args.get(i), isolate);
        if is_the_hole_object(element.deref_object()) {
            return DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        }
        element
    };
    common_array_push_2(isolate, receiver, total_args, element_provider)
}

pub unsafe fn generic_array_pop(isolate: Ptr<Isolate>, args: Ptr<BuiltinArguments>) -> TaggedObject {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        receiver.p(),
        Object::to_object_js_any_handle(isolate, args.receiver(), Ptr::null())
    );
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        raw_length_number.p(),
        Object::get_length_from_array_like(isolate, receiver)
    );
    let length = Object::number_value_object(raw_length_number.deref_object());
    // 3. If len is zero, then.
    if length == 0.0 {
        // a. Perform ? Set(O, "length", 0, true).
        if Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate)),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .is_empty()
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // b. Return undefined.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // 4. Else len > 0.
    // a. Let new_len be len-1.
    let new_length =
        DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(length - 1.0));
    // b. Let index be ! ToString(newLen).
    rt::local!(PropertyKey, index = PropertyKey::construct_direct_handle_2::<Object>(isolate, new_length));
    // c. Let element be ? Get(O, index).
    let mut element = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        element.p(),
        Object::get_property_or_element_property_key(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            *index
        )
    );
    // d. Perform ? DeletePropertyOrThrow(O, index).
    maybe_return!(
        JSReceiver::delete_property_or_element_property_key(isolate, receiver, *index, LanguageMode::Strict),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    // e. Perform ? Set(O, "length", newLen, true).
    if Object::set_property_isolate(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(receiver),
        DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
        new_length,
        StoreOrigin::MaybeKeyed,
        just(ShouldThrow::ThrowOnError),
    )
    .is_empty()
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // f. Return element.
    element.deref_object()
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.pop
    pub unsafe fn ArrayPop(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-array.prototype.pop
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_pop(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_pop(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args.receiver());
    let mut array = <DirectHandle<JSArray>>::new();
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if !is_js_array_with_extensible_fast_elements(isolate, receiver, kind.p(), array.p()) {
        return generic_array_pop(isolate, args.p());
    }
    let len: u32 = rt::f64_to_u32(Object::number_value(array.length()));
    if JSArray::has_read_only_length(array) {
        return generic_array_pop(isolate, args.p());
    }
    if len == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    if is_js_array_fast_element_moving_allowed(isolate, array.deref()) {
        return ElementsAccessor::for_kind(kind).pop(isolate, array);
    }
    // Use Slow Lookup otherwise
    let new_length = len - 1;
    assign_return_failure_on_exception_4!(
        isolate,
        result.p(),
        JSReceiver::get_element(isolate, DirectHandle::from_direct_handle_js_array(array), new_length)
    );
    // The length could have become read-only during the last get_element() call,
    // so check again.
    if JSArray::has_read_only_length(array) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_3_args_internalized_string(
                        MessageTemplate::StrictReadOnlyProperty,
                        isolate.factory().length_string(),
                        Object::type_of(isolate, DirectHandle::from_direct_handle_js_array(array)),
                        array,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut set_len_ok = false;
    assign_return_failure_on_exception!(
        isolate,
        set_len_ok.p(),
        JSArray::set_length_isolate(isolate, array, new_length)
    );
    result.deref_object()
}

/// Returns true, iff we can use ElementsAccessor for fast array modifications.
pub unsafe fn can_use_fast_array_modification(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<Object, Handle<Object>>,
    kind: Ptr<ElementsKind>,
) -> bool {
    if isolate.force_slow_path() {
        return false;
    }
    let mut array = <DirectHandle<JSArray>>::new();
    is_js_array_with_extensible_fast_elements(isolate, receiver, kind, array.p())
        && is_js_array_fast_element_moving_allowed(isolate, array.deref())
        && !JSArray::has_read_only_length(array)
}

pub unsafe fn generic_array_shift(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    length: f64,
) -> TaggedObject {
    // 4. Let first be ? Get(O, "0").
    let mut first = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        first.p(),
        Object::get_element(isolate, DirectHandle::from_direct_handle_js_receiver(receiver), 0)
    );
    // 5. Let k be 1.
    // 6. Repeat, while k < len.
    let mut k: f64 = 1.0;
    let mut should_exit = !(k < length);
    let mut for_with_handle_limit = k + 1024.0;
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            while k < length
                && (k < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                // a. Let from be ! ToString(k).
                let from = PropertyKey::new(isolate, k);
                // b. Let to be ! ToString(k-1).
                let to = PropertyKey::new(isolate, k - 1.0);
                // c. Let fromPresent be ? HasProperty(O, from).
                let mut from_present = false;
                assign_return_failure_on_exception!(
                    isolate,
                    from_present.p(),
                    JSReceiver::has_property_or_element(isolate, receiver, from)
                );
                // d. If fromPresent is true, then.
                if from_present {
                    // i. Let fromVal be ? Get(O, from).
                    let mut from_val = DirectHandle::<Object, Handle<Object>>::new();
                    assign_return_failure_on_exception_4!(
                        isolate,
                        from_val.p(),
                        Object::get_property_or_element_property_key(
                            isolate,
                            DirectHandle::from_direct_handle_js_receiver(receiver),
                            from
                        )
                    );
                    // ii. Perform ? Set(O, to, fromVal, true).
                    if Object::set_property_or_element(
                        isolate,
                        DirectHandle::from_direct_handle_js_receiver(receiver),
                        to,
                        from_val,
                        just(ShouldThrow::ThrowOnError),
                        StoreOrigin::MaybeKeyed,
                    )
                    .is_empty()
                    {
                        rt::dcheck!(isolate.has_exception());
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                } else {
                    // e. Else fromPresent is false,
                    // i. Perform ? DeletePropertyOrThrow(O, to).
                    maybe_return!(
                        JSReceiver::delete_property_or_element_property_key(
                            isolate,
                            receiver,
                            to,
                            LanguageMode::Strict
                        ),
                        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                    );
                }
                // f. Increase k by 1.
                k += 1.0;
            }
        }
        for_with_handle_limit += 1024.0;
    }
    // 7. Perform ? DeletePropertyOrThrow(O, ! ToString(len-1)).
    let new_length_key = PropertyKey::new(isolate, length - 1.0);
    maybe_return!(
        JSReceiver::delete_property_or_element_property_key(isolate, receiver, new_length_key, LanguageMode::Strict),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    // 8. Perform ? Set(O, "length", len-1, true).
    if set_length_property(isolate, receiver, rt::f64_to_usize(length - 1.0)).is_empty() {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 9. Return first.
    first.deref_object()
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.shift
    pub unsafe fn ArrayShift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-array.prototype.shift
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_shift(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_shift(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if can_use_fast_array_modification(isolate, DirectHandle::from_handle_js_any(args.receiver()), kind.p()) {
        let array = <DirectHandle<JSArray>>::from_handle(cast::<JSArray, JSAny, _, Handle_2<JSArray>>(args.receiver()));
        return ElementsAccessor::for_kind(kind).shift(isolate, array);
    }
    // 1. Let O be ? ToObject(this value).
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        receiver.p(),
        Object::to_object_js_any_handle(isolate, args.receiver(), Ptr::null())
    );
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    assign_return_failure_on_exception!(isolate, length.p(), get_length_property(isolate, receiver));
    // 3. If len is zero, then.
    if length == 0 {
        // a. Perform ? Set(O, "length", 0, true).
        if set_length_property(isolate, receiver, length).is_empty() {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // b. Return undefined.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    generic_array_shift(isolate, receiver, length as f64)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.unshift
    pub unsafe fn ArrayUnshift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-array.prototype.unshift
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_unshift(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_unshift(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK(is_js_array(*args.receiver()));
    let array = <DirectHandle<JSArray>>::from_handle(cast::<JSArray, JSAny, _, Handle_2<JSArray>>(args.receiver()));
    // These are checked in the Torque builtin.
    // DCHECK(array->map()->is_extensible());
    rt::dcheck!(!is_dictionary_elements_kind(JSObject::get_elements_kind(&array)));
    // DCHECK(is_js_array_fast_element_moving_allowed(isolate, *array));
    // DCHECK(!isolate->is_initial_array_prototype(*array));
    match_array_elements_kind_to_arguments(isolate, array, args.p(), 1, args.length().wrapping_sub(1));
    let to_add = args.length().wrapping_sub(1);
    if to_add == 0 {
        return array.length().base;
    }
    // Currently fixed arrays cannot grow too big, so we should never hit this.
    // DCHECK_LE(to_add, Smi::MAX_VALUE - Smi::to_int(array->length()));
    rt::dcheck!(!JSArray::has_read_only_length(array));
    let accessor = array.get_elements_accessor();
    let mut new_length: u32 = 0;
    assign_return_failure_on_exception!(
        isolate,
        new_length.p(),
        accessor.unshift(isolate, array, args.p(), to_add as u32)
    );
    TaggedObject::from_tagged_impl(Smi::from_int(new_length as i32).base)
}

// Array Concat -------------------------------------------------------------

/// A simple visitor visits every element of Array's.
/// The backend storage can be a fixed array for fast elements case,
/// or a dictionary for sparse array. Since Dictionary is a subtype
/// of FixedArray, the class can be used by both fast and slow cases.
/// The second parameter of the constructor, fast_elements, specifies
/// whether the storage is a FixedArray or Dictionary.
///
/// An index limit is used to deal with the situation that a result array
/// length overflows 32-bit non-negative integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConcatVisitor {
    pub isolate: Ptr<Isolate>,
    /// Always a global handle.
    pub storage: Handle<Union3<JSReceiver, FixedArray, NumberDictionary>>,
    /// Index after last seen index. Always less than or equal to
    /// JSArray::MAX_ARRAY_LENGTH.
    pub index_offset: u32,
    pub bit_field: u32,
}

impl ArrayConcatVisitor {
    #[inline]
    // DCHECK_IMPLIES(this->fast_elements(), is_fixed_array());
    pub unsafe fn new(isolate: Ptr<Isolate>, storage: DirectHandleJSReceiverFixedArray, fast_elements: bool) -> Self {
        Self {
            isolate,
            storage: isolate.global_handles().create_union(storage.deref_2()),
            index_offset: 0,
            bit_field: <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(fast_elements)
                | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(false)
                | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(is_fixed_array_heap_object(
                    storage.deref_2().base,
                ))
                | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(
                    is_fixed_array_heap_object(storage.deref_2().base)
                        || (!is_custom_elements_receiver_map(storage.arrow().arrow().base.map())
                            && !is_js_typed_array_heap_object(storage.deref_2().base)),
                ),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.clear_storage(); }

    #[inline]
    pub unsafe fn visit(&self, i: u32, elm: DirectHandle<Object, Handle<Object>>) -> bool {
        let index = self.index_offset.wrapping_add(i);
        // Note we use >=MAX_ARRAY_LENGTH instead of the more appropriate
        // >MAX_ARRAY_INDEX here due to overflowing arithmetic and
        // increase_index_offset.
        if i >= JSArray::MAX_ARRAY_LENGTH - self.index_offset {
            self.set_exceeds_array_limit(true);
            // Exception hasn't been thrown at this point. Return true to
            // break out, and caller will throw. !visit would imply that
            // there is already an exception.
            return true;
        }
        if !self.is_fixed_array() {
            maybe_return!(
                JSReceiver::create_data_property_property_key(
                    self.isolate,
                    direct_handle(cast::<
                        JSReceiver,
                        Union3<JSReceiver, FixedArray, NumberDictionary>,
                        _,
                        Handle_2<JSReceiver>,
                    >(self.storage)),
                    PropertyKey::new(self.isolate, index as f64),
                    elm,
                    just(ShouldThrow::ThrowOnError)
                ),
                false
            );
            return true;
        }
        if self.fast_elements() {
            if index < *Ptr::to(&mut self.storage_fixed_array().ulength()).value_move() {
                self.storage_fixed_array().set_value(index, elm.deref_object(), DEFAULT_MODE);
                return true;
            }
            // Our initial estimate of length was foiled, possibly by
            // getters on the arrays increasing the length of later arrays
            // during iteration.
            // This shouldn't happen in anything but pathological cases.
            self.set_dictionary_mode();
            // Fall-through to dictionary mode.
        }
        rt::dcheck!(!self.fast_elements());
        let dict = <DirectHandle<NumberDictionary>>::with_object(
            cast::<NumberDictionary, Union3<JSReceiver, FixedArray, NumberDictionary>, _, Tagged<NumberDictionary>>(
                self.storage.deref_2(),
            ),
            self.isolate,
        );
        // The object holding this backing store has just been allocated, so
        // it cannot yet be used as a prototype.
        let not_a_prototype_holder = <DirectHandle<JSObject>>::new();
        let result = NumberDictionary::set_direct_handle(
            self.isolate,
            dict,
            index,
            elm,
            not_a_prototype_holder,
            PropertyDetails::empty(PropertyCellType::NO_CELL),
        );
        if !result.is_identical_to_direct_handle(dict) {
            // Dictionary needed to grow.
            self.clear_storage();
            self.set_storage(Tagged::from_tagged(result.deref()));
        }
        true
    }

    #[inline]
    pub unsafe fn index_offset(&self) -> u32 { self.index_offset }

    #[inline]
    pub unsafe fn increase_index_offset(&self, delta: u32) {
        if JSArray::MAX_ARRAY_LENGTH - self.index_offset < delta {
            self.m().index_offset = JSArray::MAX_ARRAY_LENGTH;
        } else {
            self.m().index_offset = self.index_offset.wrapping_add(delta);
        }
        // If the initial length estimate was off (see special case in visit()),
        // but the array blowing the limit didn't contain elements beyond the
        // provided-for index range, go to dictionary mode now.
        if self.fast_elements()
            && self.index_offset
                > *Ptr::to(
                    &mut cast::<
                        FixedArrayBase,
                        Union3<JSReceiver, FixedArray, NumberDictionary>,
                        _,
                        Tagged<FixedArrayBase>,
                    >(self.storage.deref_2())
                    .ulength(),
                )
                .value_move()
        {
            self.set_dictionary_mode();
        }
    }

    #[inline]
    pub unsafe fn exceeds_array_limit(&self) -> bool {
        <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn to_array(&self) -> DirectHandle<JSArray> {
        rt::dcheck!(self.is_fixed_array());
        let array = <DirectHandle<JSArray>>::from_handle(self.isolate.factory().new_js_array(
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let length = DirectHandle::<Number, Handle<Number>>::from_handle(
            self.isolate.factory().new_number_young(self.index_offset as f64),
        );
        let map = JSObject::get_elements_transition_map(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(array),
            if self.fast_elements() { ElementsKind::HOLEY_ELEMENTS } else { ElementsKind::DICTIONARY_ELEMENTS },
        );
        let raw = array.deref();
        raw.set_length_number(length.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_elements(
            Tagged::from_tagged(self.storage_fixed_array().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        raw.set_map_isolate::<Isolate>(self.isolate, map.deref(), RELEASE_STORE);
        array
    }

    #[inline]
    pub unsafe fn to_js_receiver(&self) -> MaybeDirectHandle<JSReceiver> {
        rt::dcheck!(!self.is_fixed_array());
        let result = <DirectHandle<JSReceiver>>::from_handle(cast::<
            JSReceiver,
            Union3<JSReceiver, FixedArray, NumberDictionary>,
            _,
            Handle_2<JSReceiver>,
        >(self.storage));
        let length = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            self.isolate.factory().new_number_young(self.index_offset as f64),
        );
        // DCHECK((isolate)->has_exception());
        return_on_exception!(Object::set_property_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_receiver(result),
            DirectHandle::from_handle_internalized_string(self.isolate.factory().length_string()),
            length,
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError)
        ));
        MaybeDirectHandle::from_direct_handle(result)
    }

    #[inline]
    pub unsafe fn has_simple_elements(&self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.bit_field)
    }

    /// Convert storage to dictionary mode.
    #[inline]
    pub unsafe fn set_dictionary_mode(&self) {
        rt::dcheck!(self.fast_elements() && self.is_fixed_array());
        let current_storage = self.storage_fixed_array();
        let current_length = *Ptr::to(&mut current_storage.ulength()).value_move();
        let mut slow_storage =
            <DirectHandle<NumberDictionary>>::from_handle(HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                self.isolate,
                current_length,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let for_with_handle_isolate = self.isolate;
        let mut i: u32 = 0;
        let mut should_exit = !(i < current_length);
        let mut for_with_handle_limit = i.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                rt::scoped!(HandleScope, loop_scope = HandleScope::new(for_with_handle_isolate));
                while i < current_length
                    && (i < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    let element = DirectHandle::<Object, Handle<Object>>::with_object_object(
                        current_storage.get(i),
                        self.isolate,
                    );
                    if !is_the_hole_object(element.deref_object()) {
                        // The object holding this backing store has just been allocated, so
                        // it cannot yet be used as a prototype.
                        let not_a_prototype_holder = <DirectHandle<JSObject>>::new();
                        let new_storage = NumberDictionary::set_direct_handle(
                            self.isolate,
                            slow_storage,
                            i,
                            element,
                            not_a_prototype_holder,
                            PropertyDetails::empty(PropertyCellType::NO_CELL),
                        );
                        if !new_storage.is_identical_to_direct_handle(slow_storage) {
                            slow_storage = loop_scope
                                .close_and_escape_direct_handle::<_, _, Tagged<NumberDictionary>>(new_storage);
                        }
                    }
                    i += 1;
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
        self.clear_storage();
        self.set_storage(Tagged::from_tagged(slow_storage.deref()));
        self.set_fast_elements(false);
    }

    #[inline]
    pub unsafe fn clear_storage(&self) { GlobalHandles::destroy_with_location(self.storage.location()); }

    #[inline]
    pub unsafe fn set_storage(&self, storage: Tagged<FixedArray>) {
        rt::dcheck!(self.is_fixed_array());
        rt::dcheck!(self.has_simple_elements());
        self.m().storage = Handle::<Union3<JSReceiver, FixedArray, NumberDictionary>>::from_handle(
            self.isolate.global_handles().create(storage),
        );
    }

    #[inline]
    pub unsafe fn fast_elements(&self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_fast_elements(&self, fast: bool) {
        self.m().bit_field = <BitField<bool, 0, 1>>::update::<
            { <BitField<bool, 0, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_0 },
        >(self.bit_field, fast);
    }

    #[inline]
    pub unsafe fn set_exceeds_array_limit(&self, exceeds: bool) {
        self.m().bit_field = <BitField<bool, 1, 1>>::update::<
            { <BitField<bool, 1, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_1 },
        >(self.bit_field, exceeds);
    }

    #[inline]
    pub unsafe fn is_fixed_array(&self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    // DCHECK(is_fixed_array());
    // DCHECK(has_simple_elements());
    pub unsafe fn storage_fixed_array(&self) -> DirectHandle<FixedArray> {
        DirectHandle::from_handle(cast::<
            FixedArray,
            Union3<JSReceiver, FixedArray, NumberDictionary>,
            _,
            Handle_2<FixedArray>,
        >(self.storage))
    }
}

impl rt::Destroy for ArrayConcatVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConcatVisitor) { ArrayConcatVisitor::destroy(&*this) }
}

pub unsafe fn estimate_element_count(isolate: Ptr<Isolate>, array: DirectHandle<JSArray>) -> u32 {
    let length: u32 = rt::f64_to_u32(Object::number_value(array.length()));
    let mut element_count: i32 = 0;
    match array.get_elements_kind() {
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS => {
            // Fast elements can't have lengths that are not representable by
            // a 32-bit signed integer.
            const { assert!(FixedArray::MAX_LENGTH as i32 >= 0) };
            let fast_length = length as i32;
            let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements());
            for i in 0..fast_length {
                if !is_the_hole_object(elements.get(i as u32)) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        ElementsKind::PACKED_DOUBLE_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => 'switch: {
            // Fast elements can't have lengths that are not representable by
            // a 32-bit signed integer.
            const { assert!(MAX_LENGTH as i32 >= 0) };
            let fast_length = length as i32;
            if is_fixed_array_heap_object(array.elements().base) {
                // DCHECK_EQ(Cast<FixedArray>(array->elements())->ulength().value(), 0);
                break 'switch;
            }
            let elements = cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements());
            for i in 0..fast_length {
                if !elements.is_the_hole(i as u32) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            let dictionary = cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(array.elements());
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let range = dictionary.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let i = begin.deref();
                let key = dictionary.key_at::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }>(i);
                if HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, key) {
                    element_count = element_count.wrapping_add(1);
                }
                begin.inc();
            }
        }
        ElementsKind::UINT8_ELEMENTS
        | ElementsKind::INT8_ELEMENTS
        | ElementsKind::UINT16_ELEMENTS
        | ElementsKind::INT16_ELEMENTS
        | ElementsKind::UINT32_ELEMENTS
        | ElementsKind::INT32_ELEMENTS
        | ElementsKind::BIGUINT64_ELEMENTS
        | ElementsKind::BIGINT64_ELEMENTS
        | ElementsKind::UINT8_CLAMPED_ELEMENTS
        | ElementsKind::FLOAT32_ELEMENTS
        | ElementsKind::FLOAT64_ELEMENTS
        | ElementsKind::FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
        | ElementsKind::RAB_GSAB_INT8_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
        | ElementsKind::RAB_GSAB_INT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
        | ElementsKind::RAB_GSAB_INT32_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
            // External arrays are always dense.
            return length;
        }
        ElementsKind::NO_ELEMENTS => return 0,
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS
        | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
        | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
        | ElementsKind::WASM_ARRAY_ELEMENTS => {
            unreachable!();
        }
    }
    // As an estimate, we assume that the prototype doesn't contain any
    // inherited elements.
    element_count as u32
}

pub unsafe fn collect_element_indices(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    range: u32,
    indices: Ptr<vector<u32, allocator<u32>>>,
) {
    let kind = object.get_elements_kind();
    match kind {
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS => {
            let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(object.elements());
            let mut length = *Ptr::to(&mut elements.ulength()).value_move();
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !is_the_hole_object(elements.get(i)) {
                    indices.push_back_copy(i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => 'switch: {
            if is_fixed_array_heap_object(object.elements().base) {
                // DCHECK_EQ(object->elements()->ulength().value(), 0);
                break 'switch;
            }
            let elements = <DirectHandle<FixedDoubleArray>>::with_object(
                cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(object.elements()),
                isolate,
            );
            let mut length = *Ptr::to(&mut elements.ulength()).value_move();
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !elements.is_the_hole(i) {
                    indices.push_back_copy(i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            let dict = cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(object.elements());
            let capacity = dict.capacity();
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let mut j: u32 = 0;
            let mut should_exit = !(j < capacity);
            let mut for_with_handle_limit = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while j < capacity
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        'next: {
                            let k = dict.key_at::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }>(InternalIndex::new(j as usize));
                            if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, k) {
                                break 'next;
                            }
                            rt::dcheck!(is_number(k));
                            let index: u32 = rt::f64_to_u32(Object::number_value_object(k));
                            if index < range {
                                indices.push_back_copy(index);
                            }
                        }
                        j += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        ElementsKind::UINT8_ELEMENTS
        | ElementsKind::INT8_ELEMENTS
        | ElementsKind::UINT16_ELEMENTS
        | ElementsKind::INT16_ELEMENTS
        | ElementsKind::UINT32_ELEMENTS
        | ElementsKind::INT32_ELEMENTS
        | ElementsKind::BIGUINT64_ELEMENTS
        | ElementsKind::BIGINT64_ELEMENTS
        | ElementsKind::UINT8_CLAMPED_ELEMENTS
        | ElementsKind::FLOAT32_ELEMENTS
        | ElementsKind::FLOAT64_ELEMENTS
        | ElementsKind::FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
        | ElementsKind::RAB_GSAB_INT8_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
        | ElementsKind::RAB_GSAB_INT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
        | ElementsKind::RAB_GSAB_INT32_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
            let mut length = cast::<JSTypedArray, JSObject, _, DirectHandle<JSTypedArray>>(object).get_length();
            if range as usize <= length {
                length = range as usize;
                // We will add all indices, so we might as well clear it first
                // and avoid duplicates.
                indices.clear();
            }
            // {range} puts a cap on {length}.
            rt::dcheck!(length <= u32::MAX as usize);
            let mut i: u32 = 0;
            while (i as usize) < length {
                indices.push_back_copy(i);
                i = i.wrapping_add(1);
            }
            if length == range as usize {
                // All indices accounted for already.
                return;
            }
        }
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            let elements = object.elements();
            let raw_object = object.deref();
            let accessor = object.get_elements_accessor();
            let mut i: u32 = 0;
            while i < range {
                if accessor.has_element_fixed_array_base(isolate, raw_object, i, elements, ALL_PROPERTIES) {
                    indices.push_back_copy(i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => {
            // DCHECK(is_js_primitive_wrapper(*object));
            let js_value = cast::<JSPrimitiveWrapper, JSObject, _, DirectHandle<JSPrimitiveWrapper>>(object);
            // DCHECK(IsString(js_value->value()));
            let string = <DirectHandle<String>>::with_object(
                cast::<String, JSAny, _, Tagged<String>>(js_value.value()),
                isolate,
            );
            let mut length = string.length();
            let mut i: u32 = 0;
            let limit = length.min(range);
            while i < limit {
                indices.push_back_copy(i);
                i = i.wrapping_add(1);
            }
            let accessor = object.get_elements_accessor();
            while i < range {
                if accessor.has_element(isolate, object.deref(), i, ALL_PROPERTIES) {
                    indices.push_back_copy(i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::WASM_ARRAY_ELEMENTS => {
            // TODO(ishell): implement
            unimplemented!();
        }
        ElementsKind::NO_ELEMENTS => {}
    }
    rt::local!(
        iter = PrototypeIterator::construct(
            isolate,
            DirectHandle::from_direct_handle_js_object(object),
            WhereToStart::StartAtPrototype,
            WhereToEnd::END_AT_NULL
        )
    );
    if !iter.is_at_end() {
        // The prototype will usually have no inherited element indices,
        // but we have to check.
        // Casting to JSObject is safe because we ran {has_only_simple_elements} on
        // the receiver before, which checks the prototype chain.
        collect_element_indices(
            isolate,
            PrototypeIterator::get_current_with_iterator::<JSObject, Handle_2<JSObject>>(iter),
            range,
            indices,
        );
    }
}

pub unsafe fn iterate_elements_slow(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    length: u32,
    visitor: Ptr<ArrayConcatVisitor>,
) -> bool {
    let mut i: u32 = 0;
    let mut should_exit = !(i < length);
    let mut for_with_handle_limit = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            while i < length
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let maybe = JSReceiver::has_element(isolate, receiver, i);
                if maybe.is_nothing() {
                    return false;
                }
                if maybe.from_just() {
                    let mut element_value = DirectHandle::<Object, Handle<Object>>::new();
                    if !JSReceiver::get_element(isolate, receiver, i).to_direct_handle(element_value.p()) {
                        return false;
                    }
                    if !visitor.visit(i, element_value) {
                        return false;
                    }
                }
                i += 1;
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    visitor.increase_index_offset(length);
    true
}

/// A helper function that visits "array" elements of a JSReceiver in numerical
/// order.
///
/// The visitor argument called for each existing element in the array
/// with the element index and the element's value.
/// Afterwards it increments the base-index of the visitor by the array
/// length.
/// Returns false if any access threw an exception, otherwise true.
pub unsafe fn iterate_elements(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    visitor: Ptr<ArrayConcatVisitor>,
) -> bool {
    let mut length: u32 = 0;
    if is_js_array_heap_object(receiver.deref().base) {
        let array = cast::<JSArray, JSReceiver, _, DirectHandle<JSArray>>(receiver);
        length = rt::f64_to_u32(Object::number_value(array.length()));
    } else {
        let mut val = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_length_from_array_like(isolate, receiver).to_direct_handle_ptr(val.p()) {
            rt::dcheck!(isolate.has_exception());
            return false;
        }
        if visitor.index_offset() as f64 + Object::number_value_object(val.deref_object()) > MAX_SAFE_INTEGER {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_type_error(MessageTemplate::InvalidArrayLength).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        // TODO(caitp): Support larger element indexes (up to 2^53-1).
        if !Object::to_uint32(val.deref_object(), length.p()) {
            length = 0;
        }
        // TODO(cbruni): handle other element kind as well
        return iterate_elements_slow(isolate, receiver, length, visitor);
    }
    if !visitor.has_simple_elements() || !has_only_simple_elements(isolate, receiver.deref()) {
        return iterate_elements_slow(isolate, receiver, length, visitor);
    }
    let array = cast::<JSArray, JSReceiver, _, DirectHandle<JSArray>>(receiver);
    match array.get_elements_kind() {
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS => {
            // Disallow execution so the cached elements won't change mid execution.
            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
            // Run through the elements FixedArray and use has_element and get_element
            // to check the prototype for missing elements.
            let elements = <DirectHandle<FixedArray>>::with_object(
                cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()),
                isolate,
            );
            // DCHECK_LE(length, elements->ulength().value());
            let mut j: u32 = 0;
            let mut should_exit = !(j < length);
            let mut for_with_handle_limit = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while j < length
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let mut element_value =
                            DirectHandle::<Object, Handle<Object>>::with_object_object(elements.get(j), isolate);
                        if !is_the_hole_object(element_value.deref_object()) {
                            if !visitor.visit(j, element_value) {
                                return false;
                            }
                        } else {
                            let maybe =
                                JSReceiver::has_element(isolate, DirectHandle::from_direct_handle_js_array(array), j);
                            if maybe.is_nothing() {
                                return false;
                            }
                            if maybe.from_just() {
                                // Call get_element on array, not its prototype, or getters won't
                                // have the correct receiver.
                                if !JSReceiver::get_element(
                                    isolate,
                                    DirectHandle::from_direct_handle_js_array(array),
                                    j,
                                )
                                .to_direct_handle(element_value.p())
                                {
                                    return false;
                                }
                                if !visitor.visit(j, element_value) {
                                    return false;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => 'switch: {
            // Disallow execution so the cached elements won't change mid execution.
            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
            // Empty array is FixedArray but not FixedDoubleArray.
            if length == 0 {
                break 'switch;
            }
            // Run through the elements FixedArray and use has_element and get_element
            // to check the prototype for missing elements.
            if is_fixed_array_heap_object(array.elements().base) {
                // DCHECK_EQ(array->elements()->ulength().value(), 0);
                break 'switch;
            }
            let elements = <DirectHandle<FixedDoubleArray>>::with_object(
                cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements()),
                isolate,
            );
            // DCHECK_LE(length, elements->ulength().value());
            let mut j: u32 = 0;
            let mut should_exit = !(j < length);
            let mut for_with_handle_limit = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while j < length
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        if elements.is_the_hole(j) {
                            let maybe =
                                JSReceiver::has_element(isolate, DirectHandle::from_direct_handle_js_array(array), j);
                            if maybe.is_nothing() {
                                return false;
                            }
                            if maybe.from_just() {
                                // Call get_element on array, not its prototype, or getters won't
                                // have the correct receiver.
                                let mut element_value = DirectHandle::<Object, Handle<Object>>::new();
                                if !JSReceiver::get_element(
                                    isolate,
                                    DirectHandle::from_direct_handle_js_array(array),
                                    j,
                                )
                                .to_direct_handle(element_value.p())
                                {
                                    return false;
                                }
                                if !visitor.visit(j, element_value) {
                                    return false;
                                }
                            }
                        } else if elements.is_undefined(j) {
                            let mut element_value = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            );
                            if !visitor.visit(j, element_value) {
                                return false;
                            }
                        } else {
                            let double_value = elements.get_scalar(j);
                            let mut element_value = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                                isolate.factory().new_number_young(double_value),
                            );
                            if !visitor.visit(j, element_value) {
                                return false;
                            }
                        }
                        j += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            // Disallow execution so the cached dictionary won't change mid execution.
            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
            let dict = <DirectHandle<NumberDictionary>>::with_object(array.element_dictionary(), isolate);
            rt::scoped!(vector<u32, allocator<u32>>, indices = vector::<u32, allocator<u32>>::new());
            indices.reserve((dict.capacity() / 2) as usize);
            // Collect all indices in the object and the prototypes less
            // than length. This might introduce duplicates in the indices list.
            collect_element_indices(isolate, DirectHandle::from_direct_handle_js_array(array), length, indices.p());
            sort_wrap_iter(indices.begin_mut(), indices.end_mut());
            let n = indices.size();
            let mut j: usize = 0;
            let mut should_exit = !(j < n);
            let mut for_with_handle_limit = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while j < n
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let mut index = *indices.index_mut(j);
                        let mut element = DirectHandle::<Object, Handle<Object>>::new();
                        if !JSReceiver::get_element(isolate, DirectHandle::from_direct_handle_js_array(array), index)
                            .to_direct_handle(element.p())
                        {
                            return false;
                        }
                        if !visitor.visit(index, element) {
                            return false;
                        }
                        // Skip to next different index (i.e., omit duplicates).
                        loop {
                            j = j.wrapping_add(1);
                            if !(j < n && *indices.index_mut(j) == index) {
                                break;
                            }
                        }
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            let mut index: u32 = 0;
            let mut should_exit = !(index < length);
            let mut for_with_handle_limit = index.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while index < length
                        && (index < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let mut element = DirectHandle::<Object, Handle<Object>>::new();
                        if !JSReceiver::get_element(isolate, DirectHandle::from_direct_handle_js_array(array), index)
                            .to_direct_handle(element.p())
                        {
                            return false;
                        }
                        if !visitor.visit(index, element) {
                            return false;
                        }
                        index += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        ElementsKind::WASM_ARRAY_ELEMENTS => {
            // TODO(ishell): implement
            unimplemented!();
        }
        ElementsKind::NO_ELEMENTS => {}
        ElementsKind::UINT8_ELEMENTS
        | ElementsKind::INT8_ELEMENTS
        | ElementsKind::UINT16_ELEMENTS
        | ElementsKind::INT16_ELEMENTS
        | ElementsKind::UINT32_ELEMENTS
        | ElementsKind::INT32_ELEMENTS
        | ElementsKind::BIGUINT64_ELEMENTS
        | ElementsKind::BIGINT64_ELEMENTS
        | ElementsKind::UINT8_CLAMPED_ELEMENTS
        | ElementsKind::FLOAT32_ELEMENTS
        | ElementsKind::FLOAT64_ELEMENTS
        | ElementsKind::FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
        | ElementsKind::RAB_GSAB_INT8_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
        | ElementsKind::RAB_GSAB_INT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
        | ElementsKind::RAB_GSAB_INT32_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS
        | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
        | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => {
            unreachable!();
        }
    }
    visitor.increase_index_offset(length);
    true
}

pub unsafe fn is_concat_spreadable(isolate: Ptr<Isolate>, obj: DirectHandle<Object, Handle<Object>>) -> Maybe<bool> {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsJSReceiver,
        (),
        _,
        _,
    >(obj, receiver.p())
    {
        return just(false);
    }
    if !Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate) || receiver.has_proxy_in_prototype(isolate) {
        // Slow path if @@isConcatSpreadable has been used.
        let key = <DirectHandle<Symbol>>::from_handle(isolate.factory().is_concat_spreadable_symbol());
        let mut value = DirectHandle::<Object, Handle<Object>>::new();
        let maybe_value = Runtime::get_object_property(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle_symbol(key),
            DirectHandle::new(),
            Ptr::null(),
        );
        if !maybe_value.to_handle_direct_handle_ptr(value.p()) {
            return nothing::<bool>();
        }
        if !is_undefined_object(value.deref_object()) {
            return just(Object::boolean_value(value.deref_object(), isolate));
        }
    }
    Object::is_array(DirectHandle::from_direct_handle_js_receiver(receiver))
}

pub unsafe fn slow_array_concat(
    args: Ptr<BuiltinArguments>,
    species: DirectHandle<Object, Handle<Object>>,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let argument_count = args.length();
    let is_array_species = species.deref_object().eq(isolate.context().array_function().base.base);
    // Pass 1: estimate the length and number of elements of the result.
    // The actual length can be larger if any of the arguments have getters
    // that mutate other arguments (but will otherwise be precise).
    // The number of elements is precise if there are no inherited elements.

    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    let mut estimate_result_length: u32 = 0;
    let mut estimate_nof: u32 = 0;
    let mut i: i32 = 0;
    let mut should_exit = !(i < argument_count);
    let mut for_with_handle_limit = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            while i < argument_count
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(i));
                let length_estimate: u32;
                let element_estimate: u32;
                if is_js_array(obj.deref_object()) {
                    let array = cast::<JSArray, Object, _, DirectHandle<JSArray>>(obj);
                    length_estimate = rt::f64_to_u32(Object::number_value(array.length()));
                    if length_estimate != 0 {
                        let mut array_kind = get_packed_elements_kind(array.get_elements_kind());
                        if is_any_nonextensible_elements_kind(array_kind) {
                            array_kind = ElementsKind::PACKED_ELEMENTS;
                        }
                        kind = get_more_general_elements_kind(kind, array_kind);
                    }
                    element_estimate = estimate_element_count(isolate, array);
                } else {
                    if is_heap_object(obj.deref_object()) {
                        kind = get_more_general_elements_kind(
                            kind,
                            if is_number(obj.deref_object()) {
                                ElementsKind::PACKED_DOUBLE_ELEMENTS
                            } else {
                                ElementsKind::PACKED_ELEMENTS
                            },
                        );
                    }
                    length_estimate = 1;
                    element_estimate = 1;
                }
                // Avoid overflows by capping at MAX_ARRAY_LENGTH.
                if JSArray::MAX_ARRAY_LENGTH - estimate_result_length < length_estimate {
                    estimate_result_length = JSArray::MAX_ARRAY_LENGTH;
                } else {
                    estimate_result_length = estimate_result_length.wrapping_add(length_estimate);
                }
                if JSArray::MAX_ARRAY_LENGTH - estimate_nof < element_estimate {
                    estimate_nof = JSArray::MAX_ARRAY_LENGTH;
                } else {
                    estimate_nof = estimate_nof.wrapping_add(element_estimate);
                }
                i += 1;
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    // If estimated number of elements is more than half of length, a
    // fixed array (fast case) is more time and space-efficient than a
    // dictionary.
    let fast_case = is_array_species
        && estimate_nof.wrapping_mul(2) >= estimate_result_length
        && Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate);
    if fast_case && matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
        let mut storage = <DirectHandle<FixedArrayBase>>::from_handle(
            isolate.factory().new_fixed_double_array(estimate_result_length, AllocationType::Young),
        );
        let mut j: u32 = 0;
        let mut failure = false;
        if estimate_result_length > 0 {
            let double_storage = cast::<FixedDoubleArray, FixedArrayBase, _, DirectHandle<FixedDoubleArray>>(storage);
            for i in 0..argument_count {
                let obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(i));
                if is_smi_object(obj.deref_object()) {
                    double_storage.set(j, Smi::to_int(obj.deref_object()) as f64);
                    j = j.wrapping_add(1);
                } else if is_number(obj.deref_object()) {
                    double_storage.set(j, Object::number_value_object(obj.deref_object()));
                    j = j.wrapping_add(1);
                } else {
                    let array = cast::<JSArray, Object, _, Tagged<JSArray>>(obj.deref_object());
                    let has_array_prototype = array.has_array_prototype(isolate);
                    let mut length: u32 = rt::f64_to_u32(Object::number_value(array.length()));
                    match array.get_elements_kind() {
                        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => 'switch: {
                            // Empty array is FixedArray but not FixedDoubleArray.
                            if length == 0 {
                                break 'switch;
                            }
                            let elements =
                                cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements());
                            for k in 0..length {
                                let is_hole = elements.is_the_hole(k);
                                // V8_ENABLE_UNDEFINED_DOUBLE
                                if is_hole || elements.is_undefined(k) {
                                    if has_array_prototype && Protectors::is_no_elements_intact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                                        if is_hole {
                                            double_storage.set_the_hole(j);
                                        } else {
                                            double_storage.set_undefined(j);
                                        }
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let double_value = elements.get_scalar(k);
                                    double_storage.set(j, double_value);
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                        ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::PACKED_SMI_ELEMENTS => {
                            let the_hole = TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base,
                            );
                            let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements());
                            for k in 0..length {
                                let element = elements.get(k);
                                if element.eq(the_hole.base) {
                                    if has_array_prototype && Protectors::is_no_elements_intact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                                        double_storage.set_the_hole(j);
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let int_value = Smi::to_int(element);
                                    double_storage.set(j, int_value as f64);
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                        // DCHECK_EQ(0u, length);
                        ElementsKind::HOLEY_ELEMENTS
                        | ElementsKind::HOLEY_FROZEN_ELEMENTS
                        | ElementsKind::HOLEY_SEALED_ELEMENTS
                        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
                        | ElementsKind::PACKED_ELEMENTS
                        | ElementsKind::PACKED_FROZEN_ELEMENTS
                        | ElementsKind::PACKED_SEALED_ELEMENTS
                        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
                        | ElementsKind::DICTIONARY_ELEMENTS
                        | ElementsKind::NO_ELEMENTS => {}
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if failure {
                    break;
                }
            }
        }
        if !failure {
            return TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_js_array_with_elements_u32(storage, kind, j, AllocationType::Young)
                    .deref()
                    .base
                    .base,
            );
        }
        // In case of failure, fall through.
    }
    let mut storage = DirectHandleJSReceiverFixedArray::new();
    if fast_case {
        if estimate_result_length > FixedArray::MAX_LENGTH {
            // TODO(ishell): eventually, this should be thrown by NewFixedArrayXXX.
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayLength));
        }
        // The backing storage array must have non-existing elements to preserve
        // holes across concat operations.
        storage = DirectHandleJSReceiverFixedArray::from_handle_fixed_array(
            isolate.factory().new_fixed_array_with_holes(estimate_result_length, AllocationType::Young),
        );
    } else if is_array_species {
        if !HashTable::<NumberDictionary, NumberDictionaryShape>::try_new::<_, { MAX_CAPACITY }>(
            isolate,
            estimate_nof,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
        .to_direct_handle_number_dictionary(storage.p())
        {
            // We hit the capacity limit.
            rt::dcheck!(!isolate.has_exception());
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayLength));
        }
    } else {
        rt::dcheck!(is_constructor(species.deref_object()));
        let mut length = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::zero().base),
            isolate,
        );
        let mut storage_object = <DirectHandle<JSReceiver>>::new();
        assign_return_failure_on_exception!(
            isolate,
            storage_object.p(),
            Execution::make_object(
                isolate,
                species,
                species,
                Vector::with_data(length.p(), 1),
                SideEffectType::HasSideEffect
            )
        );
        storage = DirectHandleJSReceiverFixedArray::from_direct_handle_js_receiver(storage_object);
    }
    rt::scoped!(ArrayConcatVisitor, visitor = ArrayConcatVisitor::new(isolate, storage, fast_case));
    for i in 0..argument_count {
        let obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(i));
        let spreadable = is_concat_spreadable(isolate, obj);
        maybe_return!(
            spreadable,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        if spreadable.from_just() {
            let object = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(obj);
            if !iterate_elements(isolate, object, visitor.p()) {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
        } else {
            if !visitor.visit(0, obj) {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
            visitor.increase_index_offset(1);
        }
    }
    if visitor.exceeds_array_limit() {
        throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidArrayLength));
    }
    if is_array_species {
        return TaggedObject::from_tagged_impl(visitor.to_array().deref().base.base);
    } else {
        let mut result = <DirectHandle<JSReceiver>>::new();
        if !visitor.to_js_receiver().to(result.p()) {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        rt::dcheck!(!isolate.has_exception());
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
}

pub unsafe fn is_simple_array(isolate: Ptr<Isolate>, obj: DirectHandle<JSArray>) -> bool {
    let map = obj.map();
    // If there is only the 'length' property we are fine.
    if map.prototype().base.base.eq(isolate.native_context().initial_array_prototype().base.base)
        && map.number_of_own_descriptors() == 1
    {
        return true;
    }
    // TODO(cbruni): slower lookup for array subclasses and support slow
    // @@IsConcatSpreadable lookup.
    false
}

pub unsafe fn fast_array_concat(isolate: Ptr<Isolate>, args: Ptr<BuiltinArguments>) -> MaybeDirectHandle<JSArray> {
    if !Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate) {
        return MaybeDirectHandle::new();
    }
    // We shouldn't overflow when adding another len.
    let n_arguments = args.length();
    let mut result_len: u32 = 0;
    // Iterate through all the arguments performing checks
    // and calculating total length.
    for i in 0..n_arguments {
        let arg = args.index(i);
        if !is_js_array(arg) {
            return MaybeDirectHandle::new();
        }
        if !has_only_simple_receiver_elements(isolate, cast::<JSObject, Object, _, _>(arg)) {
            return MaybeDirectHandle::new();
        }
        // TODO(cbruni): support fast concatenation of DICTIONARY_ELEMENTS.
        if !cast::<JSObject, Object, _, Tagged<JSObject>>(arg).has_fast_elements() {
            return MaybeDirectHandle::new();
        }
        let array = <DirectHandle<JSArray>>::with_object(cast::<JSArray, Object, _, Tagged<JSArray>>(arg), isolate);
        if !is_simple_array(isolate, array) {
            return MaybeDirectHandle::new();
        }
        // The Array length is guaranteed to be <= kHalfOfMaxInt thus we won't
        // overflow.
        result_len = result_len.wrapping_add(Smi::to_uint(array.length().base));
        // Throw an Error if we overflow the FixedArray limits
        if MAX_LENGTH < result_len || FixedArray::MAX_LENGTH < result_len {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArrayLength));
        }
    }
    MaybeDirectHandle::from_direct_handle(ElementsAccessor::concat(isolate, args, n_arguments as u32, result_len))
}

impl CppBuiltin {
    /// ES6 22.1.3.1 Array.prototype.concat
    pub unsafe fn ArrayConcat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 22.1.3.1 Array.prototype.concat
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_concat(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_array_concat(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.receiver());
    if !Object::to_object_js_any_handle(isolate, args.receiver(), c"Array.prototype.concat".p())
        .to_direct_handle_js_receiver(receiver.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let _set_receiver_value_scope = rt::scoped(ChangeValueScope::<{ ArgumentsType::JS as i32 }>::new(
        isolate,
        args.p().cast(),
        BuiltinArguments::RECEIVER_INDEX,
        receiver.deref().base,
    ));
    let mut result_array = <DirectHandle<JSArray>>::new();
    // Avoid a real species read to avoid extra lookups to the array constructor
    if is_js_array(receiver.deref().base)
        && cast::<JSArray, JSAny, _, DirectHandle<JSArray>>(receiver).has_array_prototype(isolate)
        && Protectors::is_array_species_lookup_chain_intact(isolate)
    {
        if fast_array_concat(isolate, args.p()).to_handle(result_array.p()) {
            return TaggedObject::from_tagged_impl(result_array.deref().base.base);
        }
        if isolate.has_exception() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    // Reading @@species happens before anything else with a side effect, so
    // we can do it here to determine whether to take the fast path.
    let mut species = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(isolate, species.p(), Object::array_species_constructor(isolate, receiver));
    if species.deref_object().eq(isolate.array_function().deref().base.base) {
        if fast_array_concat(isolate, args.p()).to_handle(result_array.p()) {
            return TaggedObject::from_tagged_impl(result_array.deref().base.base);
        }
        if isolate.has_exception() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    slow_array_concat(args.p(), species, isolate)
}
