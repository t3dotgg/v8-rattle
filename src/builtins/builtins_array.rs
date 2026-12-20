// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array.cc

use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_move, nothing_bool};
use crate::include::v8_object::SideEffectType;
use crate::lib::algorithm::sort_ptr___wrap_iter;
use crate::lib::math::abs_f64;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorU32Allocator;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BitFieldBool0U32, BitFieldBool1U32,
    BitFieldBool2U32, BitFieldBool3U32,
};
use crate::src::base::lazy_instance::LazyInstanceImplMutex;
use crate::src::base::logging::{check, unimplemented, unreachable};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    AllocationSiteUpdateMode, AllocationType, ArgumentsType, LanguageMode, MAX_SAFE_INTEGER, MAX_UINT32,
    MinimumCapacity, RELEASE_STORE, ShouldThrow, StoreOrigin, WhereToStart,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::{Arguments, ChangeValueScope};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, maybe_return, maybe_return_null,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, Handle, HandleScope, direct_handle, direct_handle_tagged,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{cast, try_cast, try_cast_object_direct_handle};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessorVtable};
use crate::src::objects::elements_kind::{
    ElementsKind, get_more_general_elements_kind, get_packed_elements_kind, is_any_nonextensible_elements_kind,
    is_double_elements_kind, is_fast_elements_kind, is_more_general_elements_kind_transition, is_object_elements_kind,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, MAX_LENGTH};
use crate::src::objects::hash_table::{HashTable, HashTableBase, MAX_CAPACITY};
use crate::src::objects::heap_object::{
    HeapObject, is_fixed_array_heap_object, is_heap_number, is_js_array, is_js_array_heap_object,
    is_js_object_heap_object, is_js_typed_array_heap_object,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode, is_custom_elements_receiver_map};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::property_details::{ALL_PROPERTIES, PropertyCellType, PropertyDetails};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedJSPrototype, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::{Union, UnionFixedArrayJSReceiver, UnionHeapNumberBigInt};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;

#[inline]
pub unsafe fn is_js_array_fast_element_moving_allowed(isolate: *mut Isolate, receiver: Tagged<JSArray>) -> bool {
    let context = *optional::<Tagged<NativeContext>>::value_mut_3(&mut JSReceiver::get_creation_context(
        receiver.arrow() as *const JSReceiver,
    ));
    let map = HeapObject::map(receiver.arrow() as *const HeapObject);
    if Map::prototype(map.arrow())
        .base
        .base
        .eq(Context::initial_array_prototype(context.arrow() as *const Context).base.base)
        && Protectors::is_no_elements_intact(isolate)
    {
        return true;
    }
    JSObject::prototype_has_no_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(receiver))
}

#[inline]
pub unsafe fn has_simple_elements(current: Tagged<JSObject>) -> bool {
    !is_custom_elements_receiver_map(HeapObject::map(current.arrow() as *const HeapObject))
        && !{
            let object = JSObject::get_elements_accessor(current.arrow());
            ((**(object as *const *const ElementsAccessorVtable)).has_accessors)(object, rt::same_bytes(current))
        }
}

#[inline]
pub unsafe fn has_only_simple_receiver_elements(isolate: *mut Isolate, receiver: Tagged<JSObject>) -> bool {
    // Check that we have no accessors on the receiver's elements.
    if !has_simple_elements(receiver) {
        return false;
    }
    JSObject::prototype_has_no_elements(isolate, receiver)
}

#[inline]
pub unsafe fn has_only_simple_elements(isolate: *mut Isolate, receiver: Tagged<JSReceiver>) -> bool {
    rt::local!(
        iter = PrototypeIterator::construct_tagged(
            isolate,
            receiver,
            WhereToStart::StartAtReceiver,
            WhereToEnd::END_AT_NULL
        )
    );
    while !PrototypeIterator::is_at_end(iter) {
        if !is_js_object_heap_object(
            PrototypeIterator::get_current::<TaggedJSPrototype, Union<JSReceiver, Null>>(iter).base,
        ) {
            return false;
        }
        let current = PrototypeIterator::get_current::<Tagged<JSObject>, JSObject>(iter);
        if !has_simple_elements(current) {
            return false;
        }
        PrototypeIterator::advance(iter);
    }
    true
}

/// This method may transition the elements kind of the JSArray once, to make
/// sure that all elements provided as arguments in the specified range can be
/// added without further elements kinds transitions.
pub unsafe fn match_array_elements_kind_to_arguments(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    args: *mut BuiltinArguments,
    first_arg_index: i32,
    num_arguments: i32,
) {
    let args_length = (*args).length();
    if first_arg_index >= args_length {
        return;
    }
    let origin_kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
    // We do not need to transition for PACKED/HOLEY_ELEMENTS.
    if is_object_elements_kind(origin_kind) {
        return;
    }
    let mut target_kind = origin_kind;
    let last_arg_index = first_arg_index.wrapping_add(num_arguments).min(args_length);
    for i in first_arg_index..last_arg_index {
        let arg = (*args).index(i);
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
        JSObject::transition_elements_kind(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            target_kind,
        );
    }
}

/// Checks if the receiver is a JSArray with fast elements that are mutable.
/// This is enough for deleting elements, but not enough for adding them (cf.
/// is_js_array_with_addable_fast_elements). Returns |false| if not applicable.
#[inline(always)]
pub unsafe fn is_js_array_with_extensible_fast_elements(
    isolate: *mut Isolate,
    receiver: DirectHandle<Object>,
    elements_kind: *mut ElementsKind,
    array: *mut DirectHandle<JSArray>,
) -> bool {
    if !try_cast_object_direct_handle::<JSArray, (), (), (), ()>(receiver, array) {
        return false;
    }
    *elements_kind = JSObject::get_elements_kind((*array).arrow().arrow().arrow() as *const JSObject);
    if is_fast_elements_kind(*elements_kind) {
        return true;
    }
    false
}

/// Checks if the receiver is a JSArray with fast elements which can add new
/// elements. Returns |false| if not applicable.
#[inline]
pub unsafe fn is_js_array_with_addable_fast_elements(
    isolate: *mut Isolate,
    receiver: DirectHandle<Object>,
    kind: *mut ElementsKind,
    array: *mut DirectHandle<JSArray>,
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
    if Isolate::is_initial_array_prototype(isolate, (*array).deref()) {
        return false;
    }
    true
}

/// If |index| is Undefined, returns init_if_undefined.
/// If |index| is negative, returns length + index.
/// If |index| is positive, returns index.
/// Returned value is guaranteed to be in the interval of [0, length].
pub unsafe fn get_relative_index(
    isolate: *mut Isolate,
    length: usize,
    index: DirectHandle<Object>,
    init_if_undefined: usize,
) -> Maybe<usize> {
    let mut relative_index = init_if_undefined as isize;
    if !is_undefined_object(index.deref_object()) {
        let mut provided_relative_index = 0.0f64;
        if !Maybe::<f64>::to(&Object::integer_value_direct_handle(isolate, index), &raw mut provided_relative_index) {
            return Maybe::<usize>::from_null_maybe_type_usize(NULL_MAYBE);
        }
        if abs_f64(provided_relative_index) > length as f64 {
            return just_move::<usize>(if provided_relative_index < 0.0 { 0 } else { length });
        }
        relative_index = rt::f64_to_isize(provided_relative_index);
    }
    if relative_index < 0 {
        return just_move::<usize>((length as isize).wrapping_add(relative_index).max(0) as usize);
    }
    just::<usize>((relative_index as usize).min(length))
}

/// Returns "length", has "fast-path" for JSArrays.
pub unsafe fn get_length_property(isolate: *mut Isolate, receiver: DirectHandle<JSReceiver>) -> Maybe<usize> {
    if is_js_array_heap_object(receiver.deref().base) {
        let array = cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(receiver);
        let mut length: u32 = 0;
        check!(
            Object::to_array_length(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut length),
            c"Object::ToArrayLength(array->length(), &length)"
        );
        return just_move::<usize>(length as usize);
    }
    let mut raw_length_number = DirectHandle::<Object>::new();
    if !Object::get_length_from_array_like(isolate, receiver).to(&raw mut raw_length_number) {
        return Maybe::<usize>::from_null_maybe_type_usize(NULL_MAYBE);
    }
    just_move::<usize>(rt::f64_to_usize(Object::number_value_object(raw_length_number.deref_object())))
}

/// Set "length" property, has "fast-path" for JSArrays.
/// Returns Nothing if something went wrong.
pub unsafe fn set_length_property(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    length: usize,
) -> MaybeDirectHandle<Object> {
    if is_js_array_heap_object(receiver.deref().base) {
        let array = cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(receiver);
        if !JSArray::has_read_only_length(array) {
            maybe_return_null!(JSArray::set_length_isolate(isolate, array, length as u32));
            return MaybeDirectHandle::<Object>::from_direct_handle_js_receiver(receiver);
        }
    }
    MaybeDirectHandle::from_maybe_handle(Object::set_property_isolate(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as f64,
        )),
        StoreOrigin::MaybeKeyed,
        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
    ))
}

pub unsafe fn generic_array_fill(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    value: DirectHandle<Object>,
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
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                    key,
                    value,
                    just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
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
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    origin_kind: ElementsKind,
    target_kind: ElementsKind,
) -> MaybeDirectHandle<Map> {
    let map = HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject);
    // Fast check for JSArrays without properties.
    let native_context = <Tagged<Context>>::from_tagged::<NativeContext>(Map::native_context(
        HeapObject::map(map.arrow() as *const HeapObject).arrow(),
    ));
    if Context::get_initial_js_array_map(native_context.arrow(), origin_kind).base.base.eq(map.base.base) {
        let maybe_target_map = Context::get_no_cell(native_context.arrow(), Context::array_map_index(target_kind));
        let mut target_map = <Tagged<Map>>::new();
        if try_cast::<TaggedObject, Tagged<Map>, Map, Object, (), (), (), (), (), (), false>(
            maybe_target_map,
            &raw mut target_map,
        ) {
            Map::notify_leaf_map_layout_change(map.arrow(), isolate);
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<Map>, Map>(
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
    isolate: *mut Isolate,
    args: *mut BuiltinArguments,
    receiver: DirectHandle<JSReceiver>,
    value: DirectHandle<Object>,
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
    let mut array = DirectHandle::<JSArray>::new();
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if !is_js_array_with_addable_fast_elements(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
        &raw mut kind,
        &raw mut array,
    ) {
        return false;
    }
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
    let origin_kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
    let mut target_kind = Object::optimal_elements_kind(value.deref_object());
    if target_kind != origin_kind {
        // Use a short-lived HandleScope to avoid creating several copies of the
        // elements handle which would cause issues when left-trimming later-on.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let is_replacing_all_elements =
            start == 0 && end as f64 == Object::number_value(JSArray::length(array.arrow().arrow().arrow()));
        let mut did_transition_map = false;
        if is_replacing_all_elements {
            // For the case where we are replacing all elements, we can migrate the
            // map backwards in the elements kind chain and ignore the current
            // contents of the elements array.
            let mut new_map = DirectHandle::<Map>::new();
            if get_replaced_elements_kinds_map(isolate, array, origin_kind, target_kind).to_handle(&raw mut new_map) {
                let mut elements = DirectHandle::<FixedArrayBase>::with_object(
                    JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                    isolate,
                );
                if is_double_elements_kind(origin_kind) != is_double_elements_kind(target_kind)
                    || FixedArrayBase::is_cow_array(elements.arrow().arrow().arrow())
                {
                    // Reallocate the elements if doubleness doesn't match or the array is
                    // copy-on-write.
                    if is_double_elements_kind(target_kind) {
                        elements = DirectHandle::<FixedArrayBase>::from_handle(
                            FactoryBase::<Factory>::new_fixed_double_array(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                end,
                                AllocationType::Young,
                            ),
                        );
                    } else {
                        elements = DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(
                            FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                end,
                                AllocationType::Young,
                            ),
                        );
                    }
                }
                JSObject::set_map_and_elements(
                    isolate,
                    DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                    new_map,
                    elements,
                );
                if is_more_general_elements_kind_transition(origin_kind, target_kind) {
                    // Transition through the allocation site as well if present, but
                    // only if this is a forward transition.
                    JSObject::update_allocation_site::<{ AllocationSiteUpdateMode::Update as i32 }>(
                        isolate,
                        DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                        target_kind,
                    );
                }
                did_transition_map = true;
            }
        }
        if !did_transition_map {
            target_kind = get_more_general_elements_kind(origin_kind, target_kind);
            JSObject::transition_elements_kind(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                target_kind,
            );
        }
    }
    let accessor = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    ((**(accessor as *const *const ElementsAccessorVtable)).fill)(
        accessor,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_array(array)),
        rt::same_bytes(value),
        start as usize,
        end as usize,
    )
    .check();
    // It's possible the JSArray's 'length' property was assigned to after the
    // length was loaded due to user code during argument coercion of the start
    // and end parameters. The spec algorithm does a Set, meaning the length would
    // grow as needed during the fill.
    //
    // ElementAccessor::Fill is able to grow the backing store as needed, but we
    // need to ensure the JSArray's length is correctly set in case the user
    // assigned a smaller value.
    if Object::number_value(JSArray::length(array.arrow().arrow().arrow())) < end as f64 {
        check!(
            Maybe::<bool>::from_just_mut(&mut ((**(accessor as *const *const ElementsAccessorVtable)).set_length)(
                accessor,
                isolate,
                rt::same_bytes(array),
                end
            )),
            c"accessor->SetLength(isolate, array, end).FromJust()"
        );
    }
    true
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.fill
    pub unsafe fn ArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.fill
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_prototype_fill(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_array_prototype_fill(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut receiver,
        Object::to_object_js_any_handle(isolate, args.receiver(), std::ptr::null::<i8>()),
        isolate
    );
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    if !Maybe::<usize>::to(&get_length_property(isolate, receiver), &raw mut length) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 3. Let relativeStart be ? ToInteger(start).
    // 4. If relativeStart < 0, let k be max((len + relativeStart), 0);
    //    else let k be min(relativeStart, len).
    let start = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut start_index: usize = 0;
    if !Maybe::<usize>::to(&get_relative_index(isolate, length, start, 0), &raw mut start_index) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 5. If end is undefined, let relativeEnd be len;
    //    else let relativeEnd be ? ToInteger(end).
    // 6. If relativeEnd < 0, let final be max((len + relativeEnd), 0);
    //    else let final be min(relativeEnd, len).
    let end = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3));
    let mut end_index: usize = 0;
    if !Maybe::<usize>::to(&get_relative_index(isolate, length, end, length), &raw mut end_index) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if start_index >= end_index {
        return TaggedObject::from_tagged_impl(receiver.deref().base.base);
    }
    // Ensure indexes are within array bounds
    let value = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if try_fast_array_fill(isolate, &raw mut args, receiver, value, start_index, end_index) {
        return TaggedObject::from_tagged_impl(receiver.deref().base.base);
    }
    // We have observed `new Array(2**32-1).fill(0)` as a means to cause
    // intentional crashes. Annotate that situation for filtering.
    if length == SUSPICIOUS_LENGTH
        && is_js_array_heap_object(receiver.deref().base)
        && start_index == 0
        && end_index == length
    {
        if Isolate::has_crash_key_string_callbacks(isolate) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(CRASH_KEY_MUTEX.p())));
            if CRASH_KEY_GUARD.begin() {
                *CRASH_KEY.p() = Isolate::allocate_crash_key_string(
                    isolate,
                    c"v8-oom-looks-intentional".as_ptr(),
                    CrashKeySize::Size32,
                );
                CRASH_KEY_GUARD.end();
            }
            Isolate::set_crash_key_string(
                isolate,
                *CRASH_KEY.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"true".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }
    generic_array_fill(isolate, receiver, value, start_index as f64, end_index as f64)
}

/// We have observed `new Array(2**32-1).fill(0)` as a means to cause
/// intentional crashes. Annotate that situation for filtering.
pub const SUSPICIOUS_LENGTH: usize = MAX_UINT32 as usize;

pub static CRASH_KEY_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub static CRASH_KEY: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static CRASH_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn common_array_push_generic_array_push_closure(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    total_args: u32,
    element_provider: *mut GenericArrayPushClosure,
) -> TaggedObject {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut raw_length_number,
        Object::get_length_from_array_like(isolate, receiver),
        isolate
    );
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    // (Handled by caller)

    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::number_value_object(raw_length_number.deref_object());
    if total_args as f64 > MAX_SAFE_INTEGER - length {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_object_number(
                    Isolate::factory(isolate),
                    MessageTemplate::PushPastSafeLength,
                    FactoryBase::<Factory>::new_number_from_int(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        total_args as i32,
                    ),
                    raw_length_number,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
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
            let element = DirectHandle::<Object>::from_handle(GenericArrayPushClosure::call(element_provider, i));
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::MAX_ELEMENT_INDEX as f64 {
                if Object::set_element(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                    rt::f64_to_u32(length),
                    element,
                    ShouldThrow::ThrowOnError,
                )
                .is_empty()
                {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return!(
                    Object::set_property(
                        it,
                        element,
                        StoreOrigin::MaybeKeyed,
                        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)
                    ),
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                );
            }
            // c. Let len be len+1.
            length += 1.0;
            i += 1;
        }
    }
    // 7. Perform ? Set(O, "length", len, true).
    let final_length = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
    ));
    if Object::set_property_isolate(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
        final_length,
        StoreOrigin::MaybeKeyed,
        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
    )
    .is_empty()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 8. Return len.
    final_length.deref_object()
}

pub unsafe fn common_array_push_generic_array_push_vararg_closure(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    total_args: u32,
    element_provider: *mut GenericArrayPushVarargClosure,
) -> TaggedObject {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut raw_length_number,
        Object::get_length_from_array_like(isolate, receiver),
        isolate
    );
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    // (Handled by caller)

    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::number_value_object(raw_length_number.deref_object());
    if total_args as f64 > MAX_SAFE_INTEGER - length {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_object_number(
                    Isolate::factory(isolate),
                    MessageTemplate::PushPastSafeLength,
                    FactoryBase::<Factory>::new_number_from_int(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        total_args as i32,
                    ),
                    raw_length_number,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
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
            let element = GenericArrayPushVarargClosure::call(element_provider, i);
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::MAX_ELEMENT_INDEX as f64 {
                if Object::set_element(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                    rt::f64_to_u32(length),
                    element,
                    ShouldThrow::ThrowOnError,
                )
                .is_empty()
                {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                        key,
                        LookupIteratorConfiguration::DEFAULT
                    )
                );
                maybe_return!(
                    Object::set_property(
                        it,
                        element,
                        StoreOrigin::MaybeKeyed,
                        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)
                    ),
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                );
            }
            // c. Let len be len+1.
            length += 1.0;
            i += 1;
        }
    }
    // 7. Perform ? Set(O, "length", len, true).
    let final_length = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
    ));
    if Object::set_property_isolate(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
        final_length,
        StoreOrigin::MaybeKeyed,
        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
    )
    .is_empty()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 8. Return len.
    final_length.deref_object()
}

pub unsafe fn generic_array_push(isolate: *mut Isolate, mut args: *mut BuiltinArguments) -> TaggedObject {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut receiver,
        Object::to_object_js_any_handle(isolate, (*args).receiver(), std::ptr::null::<i8>()),
        isolate
    );
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    let arg_count = (*args).length().wrapping_sub(1);
    let mut element_provider = GenericArrayPushClosure { args: &raw mut args };
    common_array_push_generic_array_push_closure(isolate, receiver, arg_count as u32, &raw mut element_provider)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericArrayPushClosure {
    pub args: *mut *mut BuiltinArguments,
}

impl GenericArrayPushClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> Handle<Object> {
        (**(*this).args).at::<Object>(i.wrapping_add(1) as i32)
    }
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.push
    pub unsafe fn ArrayPush(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.push
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_push(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_array_push(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    let mut array = DirectHandle::<JSArray>::new();
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if !is_js_array_with_addable_fast_elements(isolate, receiver, &raw mut kind, &raw mut array) {
        return generic_array_push(isolate, &raw mut args);
    }
    let has_read_only_length = JSArray::has_read_only_length(array);
    if has_read_only_length {
        return generic_array_push(isolate, &raw mut args);
    }
    // Fast Elements Path
    let to_add = args.length().wrapping_sub(1);
    if to_add == 0 {
        let len: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow().arrow().arrow())));
        return FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            len,
        )
        .deref_3()
        .base;
    }
    // Currently fixed arrays cannot grow too big, so we should never hit this.
    // Need to ensure that the values to be pushed can be contained in the array.
    match_array_elements_kind_to_arguments(isolate, array, &raw mut args, 1, args.length().wrapping_sub(1));
    let accessor = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    let mut new_length: u32 = 0;
    if !Maybe::<u32>::to(
        &((**(accessor as *const *const ElementsAccessorVtable)).push)(
            accessor,
            isolate,
            rt::same_bytes(array),
            &raw mut args,
            to_add as u32,
        ),
        &raw mut new_length,
    ) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        new_length,
    )
    .deref_3()
    .base
}

pub unsafe fn generic_array_push_vararg(
    mut isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    mut merged_args: DirectHandle<FixedArray>,
) -> TaggedObject {
    let total_args = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
        merged_args.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    let mut element_provider =
        GenericArrayPushVarargClosure { merged_args: &raw mut merged_args, isolate: &raw mut isolate };
    common_array_push_generic_array_push_vararg_closure(isolate, receiver, total_args, &raw mut element_provider)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericArrayPushVarargClosure {
    pub merged_args: *mut DirectHandle<FixedArray>,
    pub isolate: *mut *mut Isolate,
}

impl GenericArrayPushVarargClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> DirectHandle<Object> {
        let element = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                (*(*this).merged_args).arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            *(*this).isolate,
        );
        if is_the_hole_object(element.deref_object()) {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                *(*this).isolate,
            )
                as *mut FactoryBase<Factory>));
        }
        element
    }
}

pub unsafe fn generic_array_pop(isolate: *mut Isolate, args: *mut BuiltinArguments) -> TaggedObject {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut receiver,
        Object::to_object_js_any_handle(isolate, (*args).receiver(), std::ptr::null::<i8>()),
        isolate
    );
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut raw_length_number,
        Object::get_length_from_array_like(isolate, receiver),
        isolate
    );
    let length = Object::number_value_object(raw_length_number.deref_object());
    // 3. If len is zero, then.
    if length == 0.0 {
        // a. Perform ? Set(O, "length", 0, true).
        if Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::zero(),
                isolate,
            )),
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .is_empty()
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // b. Return undefined.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // 4. Else len > 0.
    // a. Let new_len be len-1.
    let new_length = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length - 1.0,
    ));
    // b. Let index be ! ToString(newLen).
    rt::local!(PropertyKey, index = PropertyKey::construct::<Object>(isolate, new_length));
    // c. Let element be ? Get(O, index).
    let mut element = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut element,
        Object::get_property_or_element_property_key(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            *index
        ),
        isolate
    );
    // d. Perform ? DeletePropertyOrThrow(O, index).
    maybe_return!(
        JSReceiver::delete_property_or_element_property_key(isolate, receiver, *index, LanguageMode::Strict),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    // e. Perform ? Set(O, "length", newLen, true).
    if Object::set_property_isolate(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
        new_length,
        StoreOrigin::MaybeKeyed,
        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
    )
    .is_empty()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // f. Return element.
    element.deref_object()
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.pop
    pub unsafe fn ArrayPop(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.pop
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_pop(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_array_pop(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::from_handle_js_any(args.receiver());
    let mut array = DirectHandle::<JSArray>::new();
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if !is_js_array_with_extensible_fast_elements(isolate, receiver, &raw mut kind, &raw mut array) {
        return generic_array_pop(isolate, &raw mut args);
    }
    let len: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow().arrow().arrow())));
    if JSArray::has_read_only_length(array) {
        return generic_array_pop(isolate, &raw mut args);
    }
    if len == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let mut result = DirectHandle::<Object>::new();
    if is_js_array_fast_element_moving_allowed(isolate, array.deref()) {
        let object = ElementsAccessor::for_kind(kind);
        return ((**(object as *const *const ElementsAccessorVtable)).pop)(object, isolate, rt::same_bytes(array));
    }
    // Use Slow Lookup otherwise
    let new_length = len - 1;
    assign_return_failure_on_exception_2!(
        &raw mut result,
        JSReceiver::get_element(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_array(array), new_length),
        isolate
    );
    // The length could have become read-only during the last get_element() call,
    // so check again.
    if JSArray::has_read_only_length(array) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_and_args_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::StrictReadOnlyProperty,
                    FactoryBase::<Factory>::length_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    Object::type_of(isolate, DirectHandle::<Object>::from_direct_handle_js_array(array)),
                    array,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut set_len_ok = false;
    if !Maybe::<bool>::to(&JSArray::set_length_isolate(isolate, array, new_length), &raw mut set_len_ok) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    result.deref_object()
}

/// Returns true, iff we can use ElementsAccessor for fast array modifications.
pub unsafe fn can_use_fast_array_modification(
    isolate: *mut Isolate,
    receiver: DirectHandle<Object>,
    kind: *mut ElementsKind,
) -> bool {
    if Isolate::force_slow_path(isolate) {
        return false;
    }
    let mut array = DirectHandle::<JSArray>::new();
    is_js_array_with_extensible_fast_elements(isolate, receiver, kind, &raw mut array)
        && is_js_array_fast_element_moving_allowed(isolate, array.deref())
        && !JSArray::has_read_only_length(array)
}

pub unsafe fn generic_array_shift(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    length: f64,
) -> TaggedObject {
    // 4. Let first be ? Get(O, "0").
    let mut first = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut first,
        Object::get_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            0
        ),
        isolate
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
                if !Maybe::<bool>::to(
                    &JSReceiver::has_property_or_element(isolate, receiver, from),
                    &raw mut from_present,
                ) {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
                // d. If fromPresent is true, then.
                if from_present {
                    // i. Let fromVal be ? Get(O, from).
                    let mut from_val = DirectHandle::<Object>::new();
                    assign_return_failure_on_exception_2!(
                        &raw mut from_val,
                        Object::get_property_or_element_property_key(
                            isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                            from
                        ),
                        isolate
                    );
                    // ii. Perform ? Set(O, to, fromVal, true).
                    if Object::set_property_or_element(
                        isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                        to,
                        from_val,
                        just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
                        StoreOrigin::MaybeKeyed,
                    )
                    .is_empty()
                    {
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
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 9. Return first.
    first.deref_object()
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.shift
    pub unsafe fn ArrayShift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.shift
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_shift(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_array_shift(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
    if can_use_fast_array_modification(
        isolate,
        DirectHandle::<Object>::from_handle_js_any(args.receiver()),
        &raw mut kind,
    ) {
        let array = DirectHandle::<JSArray>::from_handle(cast::<
            Handle<UnionHeapNumberBigInt>,
            Handle<JSArray>,
            JSArray,
            UnionHeapNumberBigInt,
        >(args.receiver()));
        let object = ElementsAccessor::for_kind(kind);
        return ((**(object as *const *const ElementsAccessorVtable)).shift)(object, isolate, rt::same_bytes(array));
    }
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception_2!(
        &raw mut receiver,
        Object::to_object_js_any_handle(isolate, args.receiver(), std::ptr::null::<i8>()),
        isolate
    );
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    if !Maybe::<usize>::to(&get_length_property(isolate, receiver), &raw mut length) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 3. If len is zero, then.
    if length == 0 {
        // a. Perform ? Set(O, "length", 0, true).
        if set_length_property(isolate, receiver, length).is_empty() {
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
        // https://tc39.es/ecma262/#sec-array.prototype.unshift
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_unshift(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_array_unshift(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle::<JSArray>::from_handle(cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSArray>,
        JSArray,
        UnionHeapNumberBigInt,
    >(args.receiver()));
    // These are checked in the Torque builtin.
    match_array_elements_kind_to_arguments(isolate, array, &raw mut args, 1, args.length().wrapping_sub(1));
    let to_add = args.length().wrapping_sub(1);
    if to_add == 0 {
        return JSArray::length(array.arrow().arrow().arrow()).base;
    }
    // Currently fixed arrays cannot grow too big, so we should never hit this.
    let accessor = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    let mut new_length: u32 = 0;
    if !Maybe::<u32>::to(
        &((**(accessor as *const *const ElementsAccessorVtable)).unshift)(
            accessor,
            isolate,
            rt::same_bytes(array),
            &raw mut args,
            to_add as u32,
        ),
        &raw mut new_length,
    ) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(new_length as i32).base)
}

// Array Concat -------------------------------------------------------------

/// *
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
    pub isolate: *mut Isolate,
    /// Always a global handle.
    pub storage: Handle<UnionFixedArrayJSReceiver>,
    /// Index after last seen index. Always less than or equal to
    /// JSArray::MAX_ARRAY_LENGTH.
    pub index_offset: u32,
    pub bit_field: u32,
}

impl ArrayConcatVisitor {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        storage: DirectHandle<UnionFixedArrayJSReceiver>,
        fast_elements: bool,
    ) -> Self {
        Self {
            isolate,
            storage: GlobalHandles::create_union::<UnionFixedArrayJSReceiver>(
                Isolate::global_handles(isolate),
                storage.deref_2(),
            ),
            index_offset: 0,
            bit_field: BitFieldBool0U32::encode_bool::<{ BIT_FIELD_SHIFT_0 }>(fast_elements)
                | BitFieldBool1U32::encode_bool::<{ BIT_FIELD_SHIFT_1 }>(false)
                | BitFieldBool2U32::encode_bool::<{ BIT_FIELD_SHIFT_2 }>(is_fixed_array_heap_object(
                    storage.deref_2().base,
                ))
                | BitFieldBool3U32::encode_bool::<{ BIT_FIELD_SHIFT_3 }>(
                    is_fixed_array_heap_object(storage.deref_2().base)
                        || (!is_custom_elements_receiver_map(HeapObject::map(storage.arrow().arrow_2().base.arrow()))
                            && !is_js_typed_array_heap_object(storage.deref_2().base)),
                ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::clear_storage(this); }

    #[inline]
    pub unsafe fn visit(this: *mut Self, i: u32, elm: DirectHandle<Object>) -> bool {
        let index = (*this).index_offset.wrapping_add(i);
        // Note we use >=MAX_ARRAY_LENGTH instead of the more appropriate
        // >MAX_ARRAY_INDEX here due to overflowing arithmetic and
        // increase_index_offset.
        if i >= JSArray::MAX_ARRAY_LENGTH - (*this).index_offset {
            Self::set_exceeds_array_limit(this, true);
            // Exception hasn't been thrown at this point. Return true to
            // break out, and caller will throw. !visit would imply that
            // there is already an exception.
            return true;
        }
        if !Self::is_fixed_array(this) {
            maybe_return!(
                JSReceiver::create_data_property_property_key(
                    (*this).isolate,
                    direct_handle::<JSReceiver>(cast::<
                        Handle<UnionFixedArrayJSReceiver>,
                        Handle<JSReceiver>,
                        JSReceiver,
                        UnionFixedArrayJSReceiver,
                    >((*this).storage)),
                    PropertyKey::new((*this).isolate, index as f64),
                    elm,
                    just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)
                ),
                false
            );
            return true;
        }
        if Self::fast_elements(this) {
            if index
                < *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    Self::storage_fixed_array(this).arrow().arrow().arrow() as *const FixedArrayBase,
                ))
            {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    Self::storage_fixed_array(this).arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index,
                    elm.deref_object(),
                    DEFAULT_MODE,
                );
                return true;
            }
            // Our initial estimate of length was foiled, possibly by
            // getters on the arrays increasing the length of later arrays
            // during iteration.
            // This shouldn't happen in anything but pathological cases.
            Self::set_dictionary_mode(this);
            // Fall-through to dictionary mode.
        }
        let dict = DirectHandle::<NumberDictionary>::with_object(
            cast::<
                TaggedUnion<UnionFixedArrayJSReceiver>,
                Tagged<NumberDictionary>,
                NumberDictionary,
                UnionFixedArrayJSReceiver,
            >((*this).storage.deref_2()),
            (*this).isolate,
        );
        // The object holding this backing store has just been allocated, so
        // it cannot yet be used as a prototype.
        let not_a_prototype_holder = DirectHandle::<JSObject>::new();
        let result = NumberDictionary::set_direct_handle(
            (*this).isolate,
            dict,
            index,
            elm,
            not_a_prototype_holder,
            PropertyDetails::empty(PropertyCellType::NoCell),
        );
        if !result.is_identical_to_direct_handle::<NumberDictionary>(dict) {
            // Dictionary needed to grow.
            Self::clear_storage(this);
            Self::set_storage(this, <Tagged<FixedArray>>::from_tagged::<NumberDictionary>(result.deref()));
        }
        true
    }

    #[inline]
    pub unsafe fn index_offset(this: *const Self) -> u32 { (*this).index_offset }

    #[inline]
    pub unsafe fn increase_index_offset(this: *mut Self, delta: u32) {
        if JSArray::MAX_ARRAY_LENGTH - (*this).index_offset < delta {
            (*this).index_offset = JSArray::MAX_ARRAY_LENGTH;
        } else {
            (*this).index_offset = (*this).index_offset.wrapping_add(delta);
        }
        // If the initial length estimate was off (see special case in visit()),
        // but the array blowing the limit didn't contain elements beyond the
        // provided-for index range, go to dictionary mode now.
        if Self::fast_elements(this)
            && (*this).index_offset
                > *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    cast::<
                        TaggedUnion<UnionFixedArrayJSReceiver>,
                        Tagged<FixedArrayBase>,
                        FixedArrayBase,
                        UnionFixedArrayJSReceiver,
                    >((*this).storage.deref_2())
                    .arrow(),
                ))
        {
            Self::set_dictionary_mode(this);
        }
    }

    #[inline]
    pub unsafe fn exceeds_array_limit(this: *const Self) -> bool {
        BitFieldBool1U32::decode::<{ BitFieldBool1U32::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn to_array(this: *mut Self) -> DirectHandle<JSArray> {
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
            Isolate::factory((*this).isolate),
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let length = DirectHandleHeapNumber::from_handle(FactoryBase::<Factory>::new_number_young(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            (*this).index_offset as f64,
        ));
        let map = JSObject::get_elements_transition_map(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            if Self::fast_elements(this) { ElementsKind::HOLEY_ELEMENTS } else { ElementsKind::DICTIONARY_ELEMENTS },
        );
        let raw = array.deref();
        JSArray::set_length_number(raw.arrow(), length.deref_3(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        JSObject::set_elements(
            raw.arrow() as *mut JSObject,
            <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(Self::storage_fixed_array(this).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        HeapObject::set_map_isolate::<Isolate>(
            raw.arrow() as *mut HeapObject,
            (*this).isolate,
            map.deref(),
            RELEASE_STORE,
        );
        array
    }

    #[inline]
    pub unsafe fn to_js_receiver(this: *mut Self) -> MaybeDirectHandle<JSReceiver> {
        let result = DirectHandle::<JSReceiver>::from_handle(cast::<
            Handle<UnionFixedArrayJSReceiver>,
            Handle<JSReceiver>,
            JSReceiver,
            UnionFixedArrayJSReceiver,
        >((*this).storage));
        let length = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            (*this).index_offset as f64,
        ));
        if Object::set_property_isolate(
            (*this).isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(result),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
            length,
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    #[inline]
    pub unsafe fn has_simple_elements(this: *const Self) -> bool {
        BitFieldBool3U32::decode::<{ BitFieldBool3U32::MASK_BOOL }>((*this).bit_field)
    }

    /// Convert storage to dictionary mode.
    #[inline]
    pub unsafe fn set_dictionary_mode(this: *mut Self) {
        let current_storage = Self::storage_fixed_array(this);
        let current_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            current_storage.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let mut slow_storage =
            DirectHandle::<NumberDictionary>::from_handle(HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                (*this).isolate,
                current_length,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let for_with_handle_isolate = (*this).isolate;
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
                    let element = DirectHandle::<Object>::with_object_object(
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            current_storage.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                        (*this).isolate,
                    );
                    if !is_the_hole_object(element.deref_object()) {
                        // The object holding this backing store has just been allocated, so
                        // it cannot yet be used as a prototype.
                        let not_a_prototype_holder = DirectHandle::<JSObject>::new();
                        let new_storage = NumberDictionary::set_direct_handle(
                            (*this).isolate,
                            slow_storage,
                            i,
                            element,
                            not_a_prototype_holder,
                            PropertyDetails::empty(PropertyCellType::NoCell),
                        );
                        if !new_storage.is_identical_to_direct_handle::<NumberDictionary>(slow_storage) {
                            slow_storage = HandleScope::close_and_escape_direct_handle::<NumberDictionary>(
                                &raw mut loop_scope,
                                new_storage,
                            );
                        }
                    }
                    i += 1;
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
        Self::clear_storage(this);
        Self::set_storage(this, <Tagged<FixedArray>>::from_tagged::<NumberDictionary>(slow_storage.deref()));
        Self::set_fast_elements(this, false);
    }

    #[inline]
    pub unsafe fn clear_storage(this: *mut Self) {
        GlobalHandles::destroy_with_location((*this).storage.base.location());
    }

    #[inline]
    pub unsafe fn set_storage(this: *mut Self, storage: Tagged<FixedArray>) {
        (*this).storage =
            Handle::<UnionFixedArrayJSReceiver>::from_handle::<FixedArray>(GlobalHandles::create::<FixedArray>(
                Isolate::global_handles((*this).isolate),
                storage,
            ));
    }

    #[inline]
    pub unsafe fn fast_elements(this: *const Self) -> bool {
        BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn set_fast_elements(this: *mut Self, fast: bool) {
        (*this).bit_field = BitFieldBool0U32::update::<{ BitFieldBool0U32::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
            (*this).bit_field,
            fast,
        );
    }

    #[inline]
    pub unsafe fn set_exceeds_array_limit(this: *mut Self, exceeds: bool) {
        (*this).bit_field = BitFieldBool1U32::update::<{ BitFieldBool1U32::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0>(
            (*this).bit_field,
            exceeds,
        );
    }

    #[inline]
    pub unsafe fn is_fixed_array(this: *const Self) -> bool {
        BitFieldBool2U32::decode::<{ BitFieldBool2U32::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn storage_fixed_array(this: *mut Self) -> DirectHandle<FixedArray> {
        DirectHandle::<FixedArray>::from_handle(cast::<
            Handle<UnionFixedArrayJSReceiver>,
            Handle<FixedArray>,
            FixedArray,
            UnionFixedArrayJSReceiver,
        >((*this).storage))
    }
}

impl rt::Destroy for ArrayConcatVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConcatVisitor) { ArrayConcatVisitor::destroy(this) }
}

pub unsafe fn estimate_element_count(isolate: *mut Isolate, array: DirectHandle<JSArray>) -> u32 {
    let length: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow().arrow().arrow())));
    let mut element_count: i32 = 0;
    match JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject) {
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
            let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
            );
            for i in 0..fast_length {
                if !is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
                    elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                )) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        ElementsKind::PACKED_DOUBLE_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => 'switch: {
            // Fast elements can't have lengths that are not representable by
            // a 32-bit signed integer.
            let fast_length = length as i32;
            if is_fixed_array_heap_object(JSObject::elements(array.arrow().arrow().arrow() as *const JSObject).base) {
                break 'switch;
            }
            let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
            );
            for i in 0..fast_length {
                if !FixedDoubleArray::is_the_hole(elements.arrow(), i as u32) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            let dictionary = cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
            );
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let i = InternalIndex::deref(&raw mut begin);
                let key = HashTable::<NumberDictionary, NumberDictionaryShape>::key_at(
                    dictionary.arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                    i,
                );
                if HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, key) {
                    element_count = element_count.wrapping_add(1);
                }
                InternalIndex::inc(&raw mut begin);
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
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    range: u32,
    indices: *mut VectorU32Allocator,
) {
    let kind = JSObject::get_elements_kind(object.arrow().arrow().arrow());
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
            let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                JSObject::elements(object.arrow().arrow().arrow()),
            );
            let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                elements.arrow() as *const FixedArrayBase,
            ));
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
                    elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) {
                    VectorU32Allocator::push_back(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => 'switch: {
            if is_fixed_array_heap_object(JSObject::elements(object.arrow().arrow().arrow()).base) {
                break 'switch;
            }
            let elements = DirectHandle::<FixedDoubleArray>::with_object(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    JSObject::elements(object.arrow().arrow().arrow()),
                ),
                isolate,
            );
            let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                elements.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !FixedDoubleArray::is_the_hole(elements.arrow().arrow().arrow(), i) {
                    VectorU32Allocator::push_back(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            let dict = cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(
                JSObject::elements(object.arrow().arrow().arrow()),
            );
            let capacity = HashTableBase::capacity(dict.arrow() as *const HashTableBase);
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
                            let k = HashTable::<NumberDictionary, NumberDictionaryShape>::key_at(
                                dict.arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                                InternalIndex::new(j as usize),
                            );
                            if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, k) {
                                break 'next;
                            }
                            let index: u32 = rt::f64_to_u32(Object::number_value_object(k));
                            if index < range {
                                VectorU32Allocator::push_back(indices, index);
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
            let mut length = JSTypedArray::get_length(
                cast::<DirectHandle<JSObject>, DirectHandle<JSTypedArray>, JSTypedArray, JSObject>(object)
                    .arrow()
                    .arrow()
                    .arrow(),
            );
            if range as usize <= length {
                length = range as usize;
                // We will add all indices, so we might as well clear it first
                // and avoid duplicates.
                VectorU32Allocator::clear(indices);
            }
            // {range} puts a cap on {length}.
            let mut i: u32 = 0;
            while (i as usize) < length {
                VectorU32Allocator::push_back(indices, i);
                i = i.wrapping_add(1);
            }
            if length == range as usize {
                // All indices accounted for already.
                return;
            }
        }
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            let elements = JSObject::elements(object.arrow().arrow().arrow());
            let raw_object = object.deref();
            let accessor = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
            let mut i: u32 = 0;
            while i < range {
                if ((**(accessor as *const *const ElementsAccessorVtable)).has_element)(
                    accessor,
                    isolate,
                    rt::same_bytes(raw_object),
                    i,
                    rt::same_bytes(elements),
                    ALL_PROPERTIES,
                ) {
                    VectorU32Allocator::push_back(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS => {
            let js_value =
                cast::<DirectHandle<JSObject>, DirectHandle<JSPrimitiveWrapper>, JSPrimitiveWrapper, JSObject>(object);
            let string = DirectHandle::<String>::with_object(
                cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<String>, String, UnionHeapNumberBigInt>(
                    JSPrimitiveWrapper::value(js_value.arrow().arrow().arrow()),
                ),
                isolate,
            );
            let mut length = String::length(string.arrow().arrow().arrow());
            let mut i: u32 = 0;
            let limit = length.min(range);
            while i < limit {
                VectorU32Allocator::push_back(indices, i);
                i = i.wrapping_add(1);
            }
            let accessor = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
            while i < range {
                if ElementsAccessor::has_element(accessor, isolate, object.deref(), i, ALL_PROPERTIES) {
                    VectorU32Allocator::push_back(indices, i);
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
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(object),
            WhereToStart::StartAtPrototype,
            WhereToEnd::END_AT_NULL
        )
    );
    if !PrototypeIterator::is_at_end(iter) {
        // The prototype will usually have no inherited element indices,
        // but we have to check.
        // Casting to JSObject is safe because we ran {has_only_simple_elements} on
        // the receiver before, which checks the prototype chain.
        collect_element_indices(
            isolate,
            PrototypeIterator::get_current_with_iterator::<JSObject>(iter),
            range,
            indices,
        );
    }
}

pub unsafe fn iterate_elements_slow(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    length: u32,
    visitor: *mut ArrayConcatVisitor,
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
                if Maybe::<bool>::from_just(&raw const maybe) {
                    let mut element_value = DirectHandle::<Object>::new();
                    if !JSReceiver::get_element(isolate, receiver, i).to_direct_handle(&raw mut element_value) {
                        return false;
                    }
                    if !ArrayConcatVisitor::visit(visitor, i, element_value) {
                        return false;
                    }
                }
                i += 1;
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    ArrayConcatVisitor::increase_index_offset(visitor, length);
    true
}

/// *
/// A helper function that visits "array" elements of a JSReceiver in numerical
/// order.
///
/// The visitor argument called for each existing element in the array
/// with the element index and the element's value.
/// Afterwards it increments the base-index of the visitor by the array
/// length.
/// Returns false if any access threw an exception, otherwise true.
pub unsafe fn iterate_elements(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    visitor: *mut ArrayConcatVisitor,
) -> bool {
    let mut length: u32 = 0;
    if is_js_array_heap_object(receiver.deref().base) {
        let array = cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(receiver);
        length = rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow().arrow().arrow())));
    } else {
        let mut val = DirectHandle::<Object>::new();
        if !Object::get_length_from_array_like(isolate, receiver).to(&raw mut val) {
            return false;
        }
        if ArrayConcatVisitor::index_offset(visitor) as f64 + Object::number_value_object(val.deref_object())
            > MAX_SAFE_INTEGER
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // TODO(caitp): Support larger element indexes (up to 2^53-1).
        if !Object::to_uint32(val.deref_object(), &raw mut length) {
            length = 0;
        }
        // TODO(cbruni): handle other element kind as well
        return iterate_elements_slow(isolate, receiver, length, visitor);
    }
    if !ArrayConcatVisitor::has_simple_elements(visitor) || !has_only_simple_elements(isolate, receiver.deref()) {
        return iterate_elements_slow(isolate, receiver, length, visitor);
    }
    let array = cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(receiver);
    match JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject) {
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
            let elements = DirectHandle::<FixedArray>::with_object(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                    array.arrow().arrow().arrow() as *const JSObject,
                )),
                isolate,
            );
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
                        let mut element_value = DirectHandle::<Object>::with_object_object(
                            <TaggedArrayBase<FixedArray, Object>>::get(
                                elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                j,
                            ),
                            isolate,
                        );
                        if !is_the_hole_object(element_value.deref_object()) {
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        } else {
                            let maybe = JSReceiver::has_element(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                                j,
                            );
                            if maybe.is_nothing() {
                                return false;
                            }
                            if Maybe::<bool>::from_just(&raw const maybe) {
                                // Call get_element on array, not its prototype, or getters won't
                                // have the correct receiver.
                                if !JSReceiver::get_element(
                                    isolate,
                                    DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                                    j,
                                )
                                .to_direct_handle(&raw mut element_value)
                                {
                                    return false;
                                }
                                if !ArrayConcatVisitor::visit(visitor, j, element_value) {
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
            if is_fixed_array_heap_object(JSObject::elements(array.arrow().arrow().arrow() as *const JSObject).base) {
                break 'switch;
            }
            let elements = DirectHandle::<FixedDoubleArray>::with_object(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                ),
                isolate,
            );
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
                        if FixedDoubleArray::is_the_hole(elements.arrow().arrow().arrow(), j) {
                            let maybe = JSReceiver::has_element(
                                isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                                j,
                            );
                            if maybe.is_nothing() {
                                return false;
                            }
                            if Maybe::<bool>::from_just(&raw const maybe) {
                                // Call get_element on array, not its prototype, or getters won't
                                // have the correct receiver.
                                let mut element_value = DirectHandle::<Object>::new();
                                if !JSReceiver::get_element(
                                    isolate,
                                    DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                                    j,
                                )
                                .to_direct_handle(&raw mut element_value)
                                {
                                    return false;
                                }
                                if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                    return false;
                                }
                            }
                        } else if FixedDoubleArray::is_undefined(elements.arrow().arrow().arrow(), j) {
                            let mut element_value =
                                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                ));
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        } else {
                            let double_value = FixedDoubleArray::get_scalar(elements.arrow().arrow().arrow(), j);
                            let mut element_value =
                                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    double_value,
                                ));
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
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
            let dict = DirectHandle::<NumberDictionary>::with_object(
                JSObject::element_dictionary(array.arrow().arrow().arrow() as *const JSObject),
                isolate,
            );
            rt::scoped!(VectorU32Allocator, indices = VectorU32Allocator::new());
            VectorU32Allocator::reserve(
                &raw mut indices,
                (HashTableBase::capacity(dict.arrow().arrow().arrow() as *const HashTableBase) / 2) as usize,
            );
            // Collect all indices in the object and the prototypes less
            // than length. This might introduce duplicates in the indices list.
            collect_element_indices(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                length,
                &raw mut indices,
            );
            sort_ptr___wrap_iter::<u32>(
                VectorU32Allocator::begin(&raw mut indices),
                VectorU32Allocator::end(&raw mut indices),
            );
            let n = VectorU32Allocator::size(&raw const indices);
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
                        let mut index = *VectorU32Allocator::index(&raw mut indices, j);
                        let mut element = DirectHandle::<Object>::new();
                        if !JSReceiver::get_element(
                            isolate,
                            DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                            index,
                        )
                        .to_direct_handle(&raw mut element)
                        {
                            return false;
                        }
                        if !ArrayConcatVisitor::visit(visitor, index, element) {
                            return false;
                        }
                        // Skip to next different index (i.e., omit duplicates).
                        loop {
                            j = j.wrapping_add(1);
                            if !(j < n && *VectorU32Allocator::index(&raw mut indices, j) == index) {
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
                        let mut element = DirectHandle::<Object>::new();
                        if !JSReceiver::get_element(
                            isolate,
                            DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                            index,
                        )
                        .to_direct_handle(&raw mut element)
                        {
                            return false;
                        }
                        if !ArrayConcatVisitor::visit(visitor, index, element) {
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
    ArrayConcatVisitor::increase_index_offset(visitor, length);
    true
}

pub unsafe fn is_concat_spreadable(isolate: *mut Isolate, obj: DirectHandle<Object>) -> Maybe<bool> {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle::<JSReceiver>::new();
    if !try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(obj, &raw mut receiver) {
        return just_move::<bool>(false);
    }
    if !Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate)
        || JSReceiver::has_proxy_in_prototype(receiver.arrow().arrow().arrow(), isolate)
    {
        // Slow path if @@isConcatSpreadable has been used.
        let key = DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::is_concat_spreadable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let mut value = DirectHandle::<Object>::new();
        let maybe_value = Runtime::get_object_property(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<Object>::from_direct_handle_symbol(key),
            DirectHandle::<UnionHeapNumberBigInt>::new(),
            std::ptr::null_mut::<bool>(),
        );
        if !maybe_value.to_handle(&raw mut value) {
            return nothing_bool();
        }
        if !is_undefined_object(value.deref_object()) {
            return just_move::<bool>(Object::boolean_value::<Isolate>(value.deref_object(), isolate));
        }
    }
    Object::is_array(DirectHandle::<Object>::from_direct_handle_js_receiver(receiver))
}

pub unsafe fn slow_array_concat(
    args: *mut BuiltinArguments,
    species: DirectHandle<Object>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let argument_count = (*args).length();
    let is_array_species =
        species.deref_object().base.eq(Context::array_function(Isolate::context(isolate).arrow()).base.base);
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
                let obj = DirectHandle::<Object>::from_handle((*args).at::<Object>(i));
                let length_estimate: u32;
                let element_estimate: u32;
                if is_js_array(obj.deref_object()) {
                    let array = cast::<DirectHandle<Object>, DirectHandle<JSArray>, JSArray, Object>(obj);
                    length_estimate =
                        rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow().arrow().arrow())));
                    if length_estimate != 0 {
                        let mut array_kind = get_packed_elements_kind(JSObject::get_elements_kind(
                            array.arrow().arrow().arrow() as *const JSObject,
                        ));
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
        let mut storage = DirectHandle::<FixedArrayBase>::from_handle(FactoryBase::<Factory>::new_fixed_double_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            estimate_result_length,
            AllocationType::Young,
        ));
        let mut j: u32 = 0;
        let mut failure = false;
        if estimate_result_length > 0 {
            let double_storage =
                cast::<DirectHandle<FixedArrayBase>, DirectHandle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    storage,
                );
            for i in 0..argument_count {
                let obj = DirectHandle::<Object>::from_handle((*args).at::<Object>(i));
                if is_smi_object(obj.deref_object()) {
                    FixedDoubleArray::set(
                        double_storage.arrow().arrow().arrow(),
                        j,
                        Smi::to_int(obj.deref_object()) as f64,
                    );
                    j = j.wrapping_add(1);
                } else if is_number(obj.deref_object()) {
                    FixedDoubleArray::set(
                        double_storage.arrow().arrow().arrow(),
                        j,
                        Object::number_value_object(obj.deref_object()),
                    );
                    j = j.wrapping_add(1);
                } else {
                    let array = cast::<TaggedObject, Tagged<JSArray>, JSArray, Object>(obj.deref_object());
                    let has_array_prototype = JSArray::has_array_prototype(array.arrow(), isolate);
                    let length: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow())));
                    match JSObject::get_elements_kind(array.arrow() as *const JSObject) {
                        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => 'switch: {
                            // Empty array is FixedArray but not FixedDoubleArray.
                            if length == 0 {
                                break 'switch;
                            }
                            let elements =
                                cast::<
                                    Tagged<FixedArrayBase>,
                                    Tagged<FixedDoubleArray>,
                                    FixedDoubleArray,
                                    FixedArrayBase,
                                >(JSObject::elements(array.arrow() as *const JSObject));
                            for k in 0..length {
                                let is_hole = FixedDoubleArray::is_the_hole(elements.arrow(), k);
                                // V8_ENABLE_UNDEFINED_DOUBLE
                                if is_hole || FixedDoubleArray::is_undefined(elements.arrow(), k) {
                                    if has_array_prototype && Protectors::is_no_elements_intact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                                        if is_hole {
                                            FixedDoubleArray::set_the_hole(double_storage.arrow().arrow().arrow(), j);
                                        } else {
                                            FixedDoubleArray::set_undefined(double_storage.arrow().arrow().arrow(), j);
                                        }
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let double_value = FixedDoubleArray::get_scalar(elements.arrow(), k);
                                    FixedDoubleArray::set(double_storage.arrow().arrow().arrow(), j, double_value);
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                        ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::PACKED_SMI_ELEMENTS => {
                            let the_hole = TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base,
                            );
                            let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                                JSObject::elements(array.arrow() as *const JSObject),
                            );
                            for k in 0..length {
                                let element = <TaggedArrayBase<FixedArray, Object>>::get(
                                    elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                    k,
                                );
                                if element.base.eq(the_hole.base) {
                                    if has_array_prototype && Protectors::is_no_elements_intact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
                                        FixedDoubleArray::set_the_hole(double_storage.arrow().arrow().arrow(), j);
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let int_value = Smi::to_int(element);
                                    FixedDoubleArray::set(double_storage.arrow().arrow().arrow(), j, int_value as f64);
                                }
                                j = j.wrapping_add(1);
                            }
                        }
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
                Factory::new_js_array_with_elements_u32(
                    Isolate::factory(isolate),
                    storage,
                    kind,
                    j,
                    AllocationType::Young,
                )
                .deref()
                .base
                .base,
            );
        }
        // In case of failure, fall through.
    }
    let mut storage = DirectHandle::<UnionFixedArrayJSReceiver>::new();
    if fast_case {
        if estimate_result_length > FixedArray::MAX_LENGTH {
            // TODO(ishell): eventually, this should be thrown by NewFixedArrayXXX.
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // The backing storage array must have non-existing elements to preserve
        // holes across concat operations.
        storage = DirectHandle::<UnionFixedArrayJSReceiver>::from_handle_fixed_array(
            FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                estimate_result_length,
                AllocationType::Young,
            ),
        );
    } else if is_array_species {
        if !HashTable::<NumberDictionary, NumberDictionaryShape>::try_new::<
            Isolate,
            { MAX_CAPACITY },
            Factory,
            NumberDictionary,
        >(isolate, estimate_nof, AllocationType::Young, MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY)
        .to_direct_handle_2::<UnionFixedArrayJSReceiver>(&raw mut storage)
        {
            // We hit the capacity limit.
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    } else {
        let length =
            DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
        let mut storage_object = DirectHandle::<JSReceiver>::new();
        assign_return_failure_on_exception!(
            &raw mut storage_object,
            Execution::make_object(
                isolate,
                species,
                species,
                ConstVector::<DirectHandle<Object>>::with_data(&raw const length, 1),
                SideEffectType::HasSideEffect
            ),
            isolate
        );
        storage = DirectHandle::<UnionFixedArrayJSReceiver>::from_direct_handle_js_receiver(storage_object);
    }
    rt::scoped!(ArrayConcatVisitor, visitor = ArrayConcatVisitor::new(isolate, storage, fast_case));
    for i in 0..argument_count {
        let obj = DirectHandle::<Object>::from_handle((*args).at::<Object>(i));
        let spreadable = is_concat_spreadable(isolate, obj);
        maybe_return!(
            spreadable,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
        if Maybe::<bool>::from_just(&raw const spreadable) {
            let object = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(obj);
            if !iterate_elements(isolate, object, &raw mut visitor) {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
        } else {
            if !ArrayConcatVisitor::visit(&raw mut visitor, 0, obj) {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
            ArrayConcatVisitor::increase_index_offset(&raw mut visitor, 1);
        }
    }
    if ArrayConcatVisitor::exceeds_array_limit(&raw const visitor) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_array_species {
        return TaggedObject::from_tagged_impl(ArrayConcatVisitor::to_array(&raw mut visitor).deref().base.base);
    } else {
        let mut result = DirectHandle::<JSReceiver>::new();
        if !ArrayConcatVisitor::to_js_receiver(&raw mut visitor).to(&raw mut result) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
}

pub unsafe fn is_simple_array(isolate: *mut Isolate, obj: DirectHandle<JSArray>) -> bool {
    let map = HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject);
    // If there is only the 'length' property we are fine.
    if Map::prototype(map.arrow()).base.base.eq(Context::initial_array_prototype(
        Isolate::native_context(isolate).arrow().arrow() as *const Context,
    )
    .base
    .base)
        && Map::number_of_own_descriptors(map.arrow()) == 1
    {
        return true;
    }
    // TODO(cbruni): slower lookup for array subclasses and support slow
    // @@IsConcatSpreadable lookup.
    false
}

pub unsafe fn fast_array_concat(isolate: *mut Isolate, args: *mut BuiltinArguments) -> MaybeDirectHandle<JSArray> {
    if !Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate) {
        return MaybeDirectHandle::new();
    }
    // We shouldn't overflow when adding another len.
    let n_arguments = (*args).length();
    let mut result_len: u32 = 0;
    // Iterate through all the arguments performing checks
    // and calculating total length.
    for i in 0..n_arguments {
        let arg = (*args).index(i);
        if !is_js_array(arg) {
            return MaybeDirectHandle::new();
        }
        if !has_only_simple_receiver_elements(isolate, cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(arg)) {
            return MaybeDirectHandle::new();
        }
        // TODO(cbruni): support fast concatenation of DICTIONARY_ELEMENTS.
        if !JSObject::has_fast_elements(cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(arg).arrow()) {
            return MaybeDirectHandle::new();
        }
        let array =
            DirectHandle::<JSArray>::with_object(cast::<TaggedObject, Tagged<JSArray>, JSArray, Object>(arg), isolate);
        if !is_simple_array(isolate, array) {
            return MaybeDirectHandle::new();
        }
        // The Array length is guaranteed to be <= kHalfOfMaxInt thus we won't
        // overflow.
        result_len = result_len.wrapping_add(Smi::to_uint(JSArray::length(array.arrow().arrow().arrow()).base));
        // Throw an Error if we overflow the FixedArray limits
        if MAX_LENGTH < result_len || FixedArray::MAX_LENGTH < result_len {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    MaybeDirectHandle::from_direct_handle(ElementsAccessor::concat(isolate, args, n_arguments as u32, result_len))
}

impl CppBuiltin {
    /// ES6 22.1.3.1 Array.prototype.concat
    pub unsafe fn ArrayConcat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 22.1.3.1 Array.prototype.concat
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_array_concat(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_array_concat(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.receiver());
    if !Object::to_object_js_any_handle(isolate, args.receiver(), c"Array.prototype.concat".as_ptr())
        .to_direct_handle_2::<UnionHeapNumberBigInt>(&raw mut receiver)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let _set_receiver_value_scope = rt::scoped(ChangeValueScope::<{ ArgumentsType::JS as i32 }>::new(
        isolate,
        &raw mut args as *mut Arguments<{ ArgumentsType::JS as i32 }>,
        BuiltinArguments::RECEIVER_INDEX,
        receiver.deref_3().base,
    ));
    let mut result_array = DirectHandle::<JSArray>::new();
    // Avoid a real species read to avoid extra lookups to the array constructor
    if is_js_array(receiver.deref_3().base)
        && JSArray::has_array_prototype(
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSArray>, JSArray, UnionHeapNumberBigInt>(
                receiver,
            )
            .arrow()
            .arrow()
            .arrow(),
            isolate,
        )
        && Protectors::is_array_species_lookup_chain_intact(isolate)
    {
        if fast_array_concat(isolate, &raw mut args).to_handle(&raw mut result_array) {
            return TaggedObject::from_tagged_impl(result_array.deref().base.base);
        }
        if Isolate::has_exception(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    // Reading @@species happens before anything else with a side effect, so
    // we can do it here to determine whether to take the fast path.
    let mut species = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut species,
        Object::array_species_constructor(isolate, receiver),
        isolate
    );
    if species.deref_object().base.eq(Isolate::array_function(isolate).deref().base.base) {
        if fast_array_concat(isolate, &raw mut args).to_handle(&raw mut result_array) {
            return TaggedObject::from_tagged_impl(result_array.deref().base.base);
        }
        if Isolate::has_exception(isolate) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    slow_array_concat(&raw mut args, species, isolate)
}
