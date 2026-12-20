// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array.cc

use crate::include::v8_callbacks::crash_key_size;
use crate::include::v8_maybe::{
    Just_ShouldThrow_148, Just_bool_148, Just_usize, Just_usize_148, Maybe_bool, Maybe_f64, Maybe_u32, Maybe_usize,
    Nothing_bool, kNullMaybe,
};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__math::abs::abs_f64;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1};
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kMaxSafeInteger, kMaxUInt32, kReleaseStore, kStartAtPrototype,
    kStartAtReceiver, kThrowOnError, language_mode, store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::execution::arguments::{JavaScriptArguments, JavaScriptArguments_ChangeValueScope};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_FixedDoubleArray, DirectHandle_JSAny,
    DirectHandle_JSArray, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_Number, DirectHandle_NumberDictionary, DirectHandle_Object, DirectHandle_String_, DirectHandle_Symbol,
    DirectHandle_bfd9, HandleScope, Handle_7954, Handle_Object, direct_handle_JSReceiver_Handle, direct_handle_Map,
    direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_FixedArrayBase_0e77, Cast_FixedArray_93b9, Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedDoubleArray_e8c4,
    Cast_FixedDoubleArray_f578, Cast_JSArray_JSAny_DirectHandle, Cast_JSArray_JSAny_Handle,
    Cast_JSArray_JSReceiver_DirectHandle, Cast_JSArray_Object_DirectHandle, Cast_JSArray_Object_Tagged,
    Cast_JSObject_Object_Tagged, Cast_JSReceiver_7a44, Cast_JSReceiver_Object_DirectHandle, Cast_JSTypedArray_4349,
    Cast_NumberDictionary_16ea, Cast_NumberDictionary_855e, Cast_String__JSAny_Tagged, Cast_f15d,
    TryCast_JSArray_Object_DirectHandle, TryCast_JSReceiver_Object_DirectHandle, TryCast_Map_Object_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, ElementsKind, FAST_SLOPPY_ARGUMENTS_ELEMENTS,
    FAST_STRING_WRAPPER_ELEMENTS, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, GetMoreGeneralElementsKind,
    GetPackedElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS,
    HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS,
    IsAnyNonextensibleElementsKind, IsDoubleElementsKind, IsFastElementsKind, IsMoreGeneralElementsKindTransition,
    IsObjectElementsKind, NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS,
    PACKED_NONEXTENSIBLE_ELEMENTS, PACKED_SEALED_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND, UINT16_ELEMENTS, UINT32_ELEMENTS,
    UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS, WASM_ARRAY_ELEMENTS,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase_FixedDoubleArray_f64};
use crate::src::objects::hash_table::{HashTableBase, HashTable_NumberDictionary_b611};
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray_Tagged_HeapObject, IsHeapNumber, IsJSArray, IsJSArray_Tagged_HeapObject,
    IsJSObject_Tagged_HeapObject, IsJSTypedArray_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsHeapObject, IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{IsCustomElementsReceiverMap, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::property_details::{ALL_PROPERTIES, PropertyDetails, property_cell_type};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_JSArray, Tagged_JSObject, Tagged_JSReceiver,
    Tagged_Map, Tagged_Object,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;

#[inline]
pub unsafe fn IsJSArrayFastElementMovingAllowed(isolate: *mut Isolate, receiver: Tagged_JSArray) -> bool {
    let context = *optional_Tagged_NativeContext::__Cr_value_51438(&mut JSReceiver::GetCreationContext(
        &raw const (*receiver.op_arrow()).base.base,
    ));
    let map = HeapObject::map(&raw const (*receiver.op_arrow()).base.base.base);
    if Map::prototype(map.op_arrow())
        .base
        .base
        .op_eq_1_usize(Context::initial_array_prototype(context.op_arrow() as *const Context).base.base)
        && Protectors::IsNoElementsIntact(isolate)
    {
        return true;
    }
    JSObject::PrototypeHasNoElements(isolate, Tagged_JSObject::new_JSArray(receiver))
}

#[inline]
pub unsafe fn HasSimpleElements(current: Tagged_JSObject) -> bool {
    !IsCustomElementsReceiverMap(HeapObject::map(&raw const (*current.op_arrow()).base.base))
        && !{
            let this_1 = JSObject::GetElementsAccessor(current.op_arrow());
            ((**(this_1 as *const *const ElementsAccessor_vtable)).HasAccessors)(this_1, rt::same_bytes(current))
        }
}

#[inline]
pub unsafe fn HasOnlySimpleReceiverElements(isolate: *mut Isolate, receiver: Tagged_JSObject) -> bool {
    // Check that we have no accessors on the receiver's elements.
    if !HasSimpleElements(receiver) {
        return false;
    }
    JSObject::PrototypeHasNoElements(isolate, receiver)
}

#[inline]
pub unsafe fn HasOnlySimpleElements(isolate: *mut Isolate, receiver: Tagged_JSReceiver) -> bool {
    rt::local!(iter, PrototypeIterator);
    PrototypeIterator::ctor(iter, isolate, receiver, kStartAtReceiver, PrototypeIterator::END_AT_NULL);
    while !PrototypeIterator::IsAtEnd(iter) {
        if !IsJSObject_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(iter).base) {
            return false;
        }
        let current = PrototypeIterator::GetCurrent_JSObject(iter);
        if !HasSimpleElements(current) {
            return false;
        }
        PrototypeIterator::Advance(iter);
    }
    true
}

// This method may transition the elements kind of the JSArray once, to make
// sure that all elements provided as arguments in the specified range can be
// added without further elements kinds transitions.
pub unsafe fn MatchArrayElementsKindToArguments(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    args: *mut BuiltinArguments,
    first_arg_index: i32,
    num_arguments: i32,
) {
    let args_length: i32 = (*args).length();
    if first_arg_index >= args_length {
        return;
    }
    let origin_kind = JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
    // We do not need to transition for PACKED/HOLEY_ELEMENTS.
    if IsObjectElementsKind(origin_kind) {
        return;
    }
    let mut target_kind = origin_kind;
    let last_arg_index: i32 = first_arg_index.wrapping_add(num_arguments).min(args_length);
    for i in first_arg_index..last_arg_index {
        let arg = BuiltinArguments::op_index(args, i);
        if IsHeapObject(arg) {
            if IsHeapNumber(arg) {
                target_kind = PACKED_DOUBLE_ELEMENTS;
            } else {
                target_kind = PACKED_ELEMENTS;
                break;
            }
        }
    }
    if target_kind != origin_kind {
        // Use a short-lived HandleScope to avoid creating several copies of the
        // elements handle which would cause issues when left-trimming later-on.
        let _scope = rt::scoped(HandleScope::new(isolate));
        JSObject::TransitionElementsKind(
            isolate,
            DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
            target_kind,
        );
    }
}

#[inline(always)]
pub unsafe fn IsJSArrayWithExtensibleFastElements(
    isolate: *mut Isolate,
    receiver: DirectHandle_Object,
    elements_kind: *mut ElementsKind,
    array: *mut DirectHandle_JSArray,
) -> bool {
    if !TryCast_JSArray_Object_DirectHandle(receiver, array) {
        return false;
    }
    *elements_kind = JSObject::GetElementsKind((*array).op_arrow().op_arrow().op_arrow() as *const JSObject);
    if IsFastElementsKind(*elements_kind) {
        return true;
    }
    false
}

#[inline]
pub unsafe fn IsJSArrayWithAddableFastElements(
    isolate: *mut Isolate,
    receiver: DirectHandle_Object,
    kind: *mut ElementsKind,
    array: *mut DirectHandle_JSArray,
) -> bool {
    if !IsJSArrayWithExtensibleFastElements(isolate, receiver, kind, array) {
        return false;
    }
    // If there may be elements accessors in the prototype chain, the fast path
    // cannot be used if there arguments to add to the array.
    if !IsJSArrayFastElementMovingAllowed(isolate, (*array).op_deref()) {
        return false;
    }
    // Adding elements to the array prototype would break code that makes sure
    // it has no elements. Handle that elsewhere.
    if Isolate::IsInitialArrayPrototype(isolate, (*array).op_deref()) {
        return false;
    }
    true
}

pub unsafe fn GetRelativeIndex(
    isolate: *mut Isolate,
    length: usize,
    index: DirectHandle_Object,
    init_if_undefined: usize,
) -> Maybe_usize {
    let mut relative_index = init_if_undefined as isize;
    if !IsUndefined(index.op_deref()) {
        let mut provided_relative_index = 0.0f64;
        if !Maybe_f64::To(&Object::IntegerValue_Object_DirectHandle(isolate, index), &raw mut provided_relative_index) {
            return Maybe_usize::new_NullMaybeType(kNullMaybe);
        }
        if abs_f64(provided_relative_index) > length as f64 {
            return Just_usize_148(if provided_relative_index < 0.0 { 0 } else { length });
        }
        relative_index = rt::f64_to_isize(provided_relative_index);
    }
    if relative_index < 0 {
        return Just_usize_148((length as isize).wrapping_add(relative_index).max(0) as usize);
    }
    Just_usize((relative_index as usize).min(length))
}

pub unsafe fn GetLengthProperty(isolate: *mut Isolate, receiver: DirectHandle_JSReceiver) -> Maybe_usize {
    if IsJSArray_Tagged_HeapObject(receiver.op_deref().base) {
        let array = Cast_JSArray_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
        let mut length: u32 = 0;
        rt::check!(
            Object::ToArrayLength(JSArray::length(array.op_arrow().op_arrow().op_arrow()).base, &raw mut length),
            V8_Fatal,
            c"Object::ToArrayLength(array->length(), &length)"
        );
        return Just_usize_148(length as usize);
    }
    let mut raw_length_number = DirectHandle_Object::new();
    if !Object::GetLengthFromArrayLike(isolate, receiver).To_Object(&raw mut raw_length_number) {
        return Maybe_usize::new_NullMaybeType(kNullMaybe);
    }
    Just_usize_148(rt::f64_to_usize(Object::NumberValue_Tagged_Object(raw_length_number.op_deref())))
}

pub unsafe fn SetLengthProperty(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    length: usize,
) -> MaybeDirectHandle_Object {
    if IsJSArray_Tagged_HeapObject(receiver.op_deref().base) {
        let array = Cast_JSArray_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
        if !JSArray::HasReadOnlyLength(array) {
            if JSArray::SetLength(isolate, array, length as u32).IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle_Object::new_JSReceiver(receiver);
        }
    }
    MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length as f64,
        )),
        store_origin::kMaybeKeyed,
        Just_ShouldThrow_148(kThrowOnError),
    ))
}

pub unsafe fn GenericArrayFill(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    value: DirectHandle_Object,
    start: f64,
    end: f64,
) -> Tagged_Object {
    let for_with_handle_isolate = isolate;
    let mut k = start;
    let mut should_exit: bool = !(k < end);
    let mut for_with_handle_limit: f64 = k + 1024.0;
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
            while k < end
                && (k < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                // a. Let Pk be ! ToString(k).
                let key = PropertyKey::new(isolate, k);
                if Object::SetPropertyOrElement(
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    key,
                    value,
                    Just_ShouldThrow_148(kThrowOnError),
                    store_origin::kMaybeKeyed,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
                k = k + 1.0;
            }
        }
        for_with_handle_limit += 1024.0;
    }
    // 8. Return O.
    Tagged_Object::new_TaggedImpl_1_usize(receiver.op_deref().base.base)
}

pub unsafe fn GetReplacedElementsKindsMap(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    origin_kind: ElementsKind,
    target_kind: ElementsKind,
) -> MaybeDirectHandle_Map {
    let map = HeapObject::map(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base);
    // Fast check for JSArrays without properties.
    let native_context = Tagged_Context::new_NativeContext(Map::native_context(
        HeapObject::map(map.op_arrow() as *const HeapObject).op_arrow(),
    ));
    if Context::GetInitialJSArrayMap(native_context.op_arrow(), origin_kind).base.base.op_eq_1_usize(map.base.base) {
        let maybe_target_map = Context::GetNoCell(native_context.op_arrow(), Context::ArrayMapIndex(target_kind));
        let mut target_map = Tagged_Map::new();
        if TryCast_Map_Object_Tagged(maybe_target_map, &raw mut target_map) {
            Map::NotifyLeafMapLayoutChange(map.op_arrow(), isolate);
            return MaybeDirectHandle_Map::new_Map_DirectHandle_Map(direct_handle_Map(target_map, isolate));
        }
    }
    // Ideally here we would reconfigure the map to an earlier ElementsKind with:
    // ```
    // MapUpdater{isolate, direct_handle(map, isolate)}
    //     .ReconfigureElementsKind(target_kind);
    // ```
    // However, this currently treats this as an invalid ElementsKind transition,
    // and normalizes the map.
    // TODO(leszeks): Handle this case.
    MaybeDirectHandle_Map::new()
}

pub unsafe fn TryFastArrayFill(
    isolate: *mut Isolate,
    args: *mut BuiltinArguments,
    receiver: DirectHandle_JSReceiver,
    value: DirectHandle_Object,
    start_index: usize,
    end_index: usize,
) -> bool {
    // If indices are too large, use generic path since they are stored as
    // properties, not in the element backing store.
    if end_index > kMaxUInt32 as usize {
        return false;
    }
    if !IsJSObject_Tagged_HeapObject(receiver.op_deref().base) {
        return false;
    }
    let mut array = DirectHandle_JSArray::new();
    let mut kind: ElementsKind = 0;
    if !IsJSArrayWithAddableFastElements(
        isolate,
        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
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
    // of side-effects in Array.p.fill argument resolution (`ToInteger` on `start`
    // and `end`, see: https://tc39.es/ecma262/#sec-array.prototype.fill). In
    // particular, those could have transitioned a dictionary-elements array back
    // to fast elements, by adding enough data element properties to make it dense
    // (an easy way to do this is another call to Array.p.fill).
    if end > FixedArray::kMaxLength {
        return false;
    }
    // The same side-effects can also have shrunk the length below |end| and made
    // it read-only. The spec algorithm's Set would then throw at the first index
    // past the length; leave that to the generic path.
    if JSArray::WouldChangeReadOnlyLength(array, end.wrapping_sub(1)) {
        return false;
    }
    // Need to ensure that the fill value can be contained in the array.
    let origin_kind = JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
    let mut target_kind = Object::OptimalElementsKind(value.op_deref());
    if target_kind != origin_kind {
        // Use a short-lived HandleScope to avoid creating several copies of the
        // elements handle which would cause issues when left-trimming later-on.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let is_replacing_all_elements: bool = start == 0
            && end as f64 == Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow()));
        let mut did_transition_map: bool = false;
        if is_replacing_all_elements {
            // For the case where we are replacing all elements, we can migrate the
            // map backwards in the elements kind chain and ignore the current
            // contents of the elements array.
            let mut new_map = DirectHandle_Map::new();
            if GetReplacedElementsKindsMap(isolate, array, origin_kind, target_kind).ToHandle_Map(&raw mut new_map) {
                let mut elements = DirectHandle_FixedArrayBase::new_Tagged_FixedArrayBase(
                    JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                    isolate,
                );
                if IsDoubleElementsKind(origin_kind) != IsDoubleElementsKind(target_kind)
                    || FixedArrayBase::IsCowArray(elements.op_arrow().op_arrow().op_arrow())
                {
                    // Reallocate the elements if doubleness doesn't match or the array is
                    // copy-on-write.
                    if IsDoubleElementsKind(target_kind) {
                        elements =
                            DirectHandle_FixedArrayBase::new_FixedArrayBase(FactoryBase_Factory::NewFixedDoubleArray(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                end,
                                allocation_type::kYoung,
                            ));
                    } else {
                        elements = DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(
                            FactoryBase_Factory::NewFixedArrayWithZeroes(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                end,
                                allocation_type::kYoung,
                            ),
                        );
                    }
                }
                JSObject::SetMapAndElements(
                    isolate,
                    DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
                    new_map,
                    elements,
                );
                if IsMoreGeneralElementsKindTransition(origin_kind, target_kind) {
                    // Transition through the allocation site as well if present, but
                    // only if this is a forward transition.
                    JSObject::UpdateAllocationSite_0(
                        isolate,
                        DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
                        target_kind,
                    );
                }
                did_transition_map = true;
            }
        }
        if !did_transition_map {
            target_kind = GetMoreGeneralElementsKind(origin_kind, target_kind);
            JSObject::TransitionElementsKind(
                isolate,
                DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
                target_kind,
            );
        }
    }
    let accessor = JSObject::GetElementsAccessor(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
    ((**(accessor as *const *const ElementsAccessor_vtable)).Fill)(
        accessor,
        isolate,
        rt::same_bytes(DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array)),
        rt::same_bytes(value),
        start as usize,
        end as usize,
    )
    .Check();
    // It's possible the JSArray's 'length' property was assigned to after the
    // length was loaded due to user code during argument coercion of the start
    // and end parameters. The spec algorithm does a Set, meaning the length would
    // grow as needed during the fill.
    //
    // ElementAccessor::Fill is able to grow the backing store as needed, but we
    // need to ensure the JSArray's length is correctly set in case the user
    // assigned a smaller value.
    if Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow())) < end as f64 {
        rt::check!(
            Maybe_bool::FromJust(&mut ((**(accessor as *const *const ElementsAccessor_vtable)).SetLength)(
                accessor,
                isolate,
                rt::same_bytes(array),
                end
            )),
            V8_Fatal,
            c"accessor->SetLength(isolate, array, end).FromJust()"
        );
    }
    true
}

impl CppBuiltin {
    pub unsafe fn ArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayPrototypeFill(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayPrototypeFill(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args), std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    let isolate___2 = isolate;
    if !Maybe_usize::To(&GetLengthProperty(isolate, receiver), &raw mut length) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 3. Let relativeStart be ? ToInteger(start).
    // 4. If relativeStart < 0, let k be max((len + relativeStart), 0);
    //    else let k be min(relativeStart, len).
    let start = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut start_index: usize = 0;
    let isolate___3 = isolate;
    if !Maybe_usize::To(&GetRelativeIndex(isolate, length, start, 0), &raw mut start_index) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    // 5. If end is undefined, let relativeEnd be len;
    //    else let relativeEnd be ? ToInteger(end).
    // 6. If relativeEnd < 0, let final be max((len + relativeEnd), 0);
    //    else let final be min(relativeEnd, len).
    let end = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 3));
    let mut end_index: usize = 0;
    let isolate___4 = isolate;
    if !Maybe_usize::To(&GetRelativeIndex(isolate, length, end, length), &raw mut end_index) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    if start_index >= end_index {
        return Tagged_Object::new_TaggedImpl_1_usize(receiver.op_deref().base.base);
    }
    let value = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    if TryFastArrayFill(isolate, &raw mut args, receiver, value, start_index, end_index) {
        return Tagged_Object::new_TaggedImpl_1_usize(receiver.op_deref().base.base);
    }
    // We have observed `new Array(2**32-1).fill(0)` as a means to cause
    // intentional crashes. Annotate that situation for filtering.
    if length == Builtin_Impl_ArrayPrototypeFill_kSuspiciousLength
        && IsJSArray_Tagged_HeapObject(receiver.op_deref().base)
        && start_index == 0
        && end_index == length
    {
        if Isolate::HasCrashKeyStringCallbacks(isolate) {
            let _guard =
                rt::scoped(MutexGuard::new(LazyMutex::Pointer(Builtin_Impl_ArrayPrototypeFill_crash_key_mutex.p())));
            if Builtin_Impl_ArrayPrototypeFill_crash_key_guard.begin() {
                *Builtin_Impl_ArrayPrototypeFill_crash_key.p() = Isolate::AllocateCrashKeyString(
                    isolate,
                    c"v8-oom-looks-intentional".as_ptr(),
                    crash_key_size::Size32,
                );
                Builtin_Impl_ArrayPrototypeFill_crash_key_guard.end();
            }
            Isolate::SetCrashKeyString(
                isolate,
                *Builtin_Impl_ArrayPrototypeFill_crash_key.p(),
                string_view { __data_: c"true".as_ptr(), __size_: 4 },
            );
        }
    }
    GenericArrayFill(isolate, receiver, value, start_index as f64, end_index as f64)
}

// We have observed `new Array(2**32-1).fill(0)` as a means to cause
// intentional crashes. Annotate that situation for filtering.
pub const Builtin_Impl_ArrayPrototypeFill_kSuspiciousLength: usize = kMaxUInt32 as usize;

pub static Builtin_Impl_ArrayPrototypeFill_crash_key_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static Builtin_Impl_ArrayPrototypeFill_crash_key: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Builtin_Impl_ArrayPrototypeFill_crash_key_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn local_CommonArrayPush_Lambda_ref_Isolate_ptr_DirectHandle_JSReceiver_u32_Lambda__d6733(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    total_args: u32,
    element_provider: *mut GenericArrayPush_Lambda,
) -> Tagged_Object {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::GetLengthFromArrayLike(isolate, receiver).To_Object(&raw mut raw_length_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::NumberValue_Tagged_Object(raw_length_number.op_deref());
    if total_args as f64 > kMaxSafeInteger - length {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Number_be32(
                    Isolate::factory(isolate___2),
                    message_template::kPushPastSafeLength,
                    FactoryBase_Factory::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        total_args as i32,
                    ),
                    raw_length_number,
                )
                .op_deref()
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
        let mut i: u32 = offset.wrapping_sub(100);
        while i < offset && i < total_args {
            // a. Remove the first element from args and let E be the value of the
            //    element.
            let element = DirectHandle_Object::new_Object(GenericArrayPush_Lambda::call(element_provider, i));
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::kMaxElementIndex as f64 {
                let isolate___3 = isolate;
                if Object::SetElement(
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    rt::f64_to_u32(length),
                    element,
                    kThrowOnError,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    key,
                    LookupIterator::DEFAULT,
                );
                if Object::SetProperty(it, element, store_origin::kMaybeKeyed, Just_ShouldThrow_148(kThrowOnError))
                    .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
            }
            // c. Let len be len+1.
            length = length + 1.0;
            i = i.wrapping_add(1);
        }
    }
    // 7. Perform ? Set(O, "length", len, true).
    let final_length = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length,
    ));
    let isolate___4 = isolate;
    if Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        final_length,
        store_origin::kMaybeKeyed,
        Just_ShouldThrow_148(kThrowOnError),
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    // 8. Return len.
    final_length.op_deref()
}

pub unsafe fn local_CommonArrayPush_Lambda_ref_Isolate_ptr_DirectHandle_JSReceiver_u32_Lambda__2ad54(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    total_args: u32,
    element_provider: *mut GenericArrayPushVararg_Lambda,
) -> Tagged_Object {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::GetLengthFromArrayLike(isolate, receiver).To_Object(&raw mut raw_length_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::NumberValue_Tagged_Object(raw_length_number.op_deref());
    if total_args as f64 > kMaxSafeInteger - length {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Number_be32(
                    Isolate::factory(isolate___2),
                    message_template::kPushPastSafeLength,
                    FactoryBase_Factory::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        total_args as i32,
                    ),
                    raw_length_number,
                )
                .op_deref()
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
        let mut i: u32 = offset.wrapping_sub(100);
        while i < offset && i < total_args {
            // a. Remove the first element from args and let E be the value of the
            //    element.
            let element = GenericArrayPushVararg_Lambda::call(element_provider, i);
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::kMaxElementIndex as f64 {
                let isolate___3 = isolate;
                if Object::SetElement(
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    rt::f64_to_u32(length),
                    element,
                    kThrowOnError,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    key,
                    LookupIterator::DEFAULT,
                );
                if Object::SetProperty(it, element, store_origin::kMaybeKeyed, Just_ShouldThrow_148(kThrowOnError))
                    .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
            }
            // c. Let len be len+1.
            length = length + 1.0;
            i = i.wrapping_add(1);
        }
    }
    // 7. Perform ? Set(O, "length", len, true).
    let final_length = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length,
    ));
    let isolate___4 = isolate;
    if Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        final_length,
        store_origin::kMaybeKeyed,
        Just_ShouldThrow_148(kThrowOnError),
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    // 8. Return len.
    final_length.op_deref()
}

pub unsafe fn GenericArrayPush(isolate: *mut Isolate, mut args: *mut BuiltinArguments) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, BuiltinArguments::receiver(args), std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    let arg_count: i32 = (*args).length().wrapping_sub(1);
    let mut element_provider = GenericArrayPush_Lambda { args: &raw mut args };
    local_CommonArrayPush_Lambda_ref_Isolate_ptr_DirectHandle_JSReceiver_u32_Lambda__d6733(
        isolate,
        receiver,
        arg_count as u32,
        &raw mut element_provider,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericArrayPush_Lambda {
    pub args: *mut *mut BuiltinArguments,
}

impl GenericArrayPush_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> Handle_Object {
        BuiltinArguments::at_Object(*(*this).args, i.wrapping_add(1) as i32)
    }
}

impl CppBuiltin {
    pub unsafe fn ArrayPush(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayPush(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayPush(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    let mut array = DirectHandle_JSArray::new();
    let mut kind: ElementsKind = 0;
    if !IsJSArrayWithAddableFastElements(isolate, receiver, &raw mut kind, &raw mut array) {
        return GenericArrayPush(isolate, &raw mut args);
    }
    let has_read_only_length = JSArray::HasReadOnlyLength(array);
    if has_read_only_length {
        return GenericArrayPush(isolate, &raw mut args);
    }
    // Fast Elements Path
    let to_add: i32 = args.length().wrapping_sub(1);
    if to_add == 0 {
        let len: u32 =
            rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow())));
        return FactoryBase_Factory::NewNumberFromUint_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, len)
            .op_deref()
            .base;
    }
    // Need to ensure that the values to be pushed can be contained in the array.
    MatchArrayElementsKindToArguments(isolate, array, &raw mut args, 1, args.length().wrapping_sub(1));
    let accessor = JSObject::GetElementsAccessor(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
    let mut new_length: u32 = 0;
    let isolate__ = isolate;
    if !Maybe_u32::To(
        &((**(accessor as *const *const ElementsAccessor_vtable)).Push)(
            accessor,
            isolate,
            rt::same_bytes(array),
            &raw mut args,
            to_add as u32,
        ),
        &raw mut new_length,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    FactoryBase_Factory::NewNumberFromUint_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, new_length)
        .op_deref()
        .base
}

pub unsafe fn GenericArrayPushVararg(
    mut isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    mut merged_args: DirectHandle_FixedArray,
) -> Tagged_Object {
    let total_args = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
        &raw const (*merged_args.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let mut element_provider =
        GenericArrayPushVararg_Lambda { merged_args: &raw mut merged_args, isolate: &raw mut isolate };
    local_CommonArrayPush_Lambda_ref_Isolate_ptr_DirectHandle_JSReceiver_u32_Lambda__2ad54(
        isolate,
        receiver,
        total_args,
        &raw mut element_provider,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericArrayPushVararg_Lambda {
    pub merged_args: *mut DirectHandle_FixedArray,
    pub isolate: *mut *mut Isolate,
}

impl GenericArrayPushVararg_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> DirectHandle_Object {
        let element = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                (*(*this).merged_args).op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            *(*this).isolate,
        );
        if IsTheHole(element.op_deref()) {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                *(*this).isolate,
            )
                as *mut FactoryBase_Factory));
        }
        element
    }
}

pub unsafe fn GenericArrayPop(isolate: *mut Isolate, args: *mut BuiltinArguments) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, BuiltinArguments::receiver(args), std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !Object::GetLengthFromArrayLike(isolate, receiver).To_Object(&raw mut raw_length_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let length = Object::NumberValue_Tagged_Object(raw_length_number.op_deref());
    // 3. If len is zero, then.
    if length == 0.0 {
        let isolate___3 = isolate;
        if Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::zero(), isolate)),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        // b. Return undefined.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // 4. Else len > 0.
    // a. Let new_len be len-1.
    let new_length = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length - 1.0,
    ));
    // b. Let index be ! ToString(newLen).
    rt::local!(index, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(index, isolate, new_length);
    // c. Let element be ? Get(O, index).
    let mut element = DirectHandle_Object::new();
    let isolate___4 = isolate;
    if !Object::GetPropertyOrElement(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        *index,
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut element)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    if JSReceiver::DeletePropertyOrElement(isolate, receiver, *index, language_mode::kStrict).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let isolate___5 = isolate;
    if Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        new_length,
        store_origin::kMaybeKeyed,
        Just_ShouldThrow_148(kThrowOnError),
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    // f. Return element.
    element.op_deref()
}

impl CppBuiltin {
    pub unsafe fn ArrayPop(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayPop(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayPop(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args));
    let mut array = DirectHandle_JSArray::new();
    let mut kind: ElementsKind = 0;
    if !IsJSArrayWithExtensibleFastElements(isolate, receiver, &raw mut kind, &raw mut array) {
        return GenericArrayPop(isolate, &raw mut args);
    }
    let len: u32 =
        rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow())));
    if JSArray::HasReadOnlyLength(array) {
        return GenericArrayPop(isolate, &raw mut args);
    }
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut result = DirectHandle_Object::new();
    if IsJSArrayFastElementMovingAllowed(isolate, array.op_deref()) {
        let this_1 = ElementsAccessor::ForKind(kind);
        return ((**(this_1 as *const *const ElementsAccessor_vtable)).Pop)(this_1, isolate, rt::same_bytes(array));
    }
    // Use Slow Lookup otherwise
    let new_length: u32 = len.wrapping_sub(1);
    let isolate__ = isolate;
    if !JSReceiver::GetElement(isolate, DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array), new_length)
        .To_Object_DirectHandle_Object_ptr(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // The length could have become read-only during the last GetElement() call,
    // so check again.
    if JSArray::HasReadOnlyLength(array) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_32ef(
                    Isolate::factory(isolate___2),
                    message_template::kStrictReadOnlyProperty,
                    FactoryBase_Factory::length_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    Object::TypeOf(isolate, DirectHandle_Object::new_JSArray_DirectHandle_JSArray(array)),
                    array,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut set_len_ok = false;
    let isolate___3 = isolate;
    if !Maybe_bool::To(&JSArray::SetLength(isolate, array, new_length), &raw mut set_len_ok) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn CanUseFastArrayModification(
    isolate: *mut Isolate,
    receiver: DirectHandle_Object,
    kind: *mut ElementsKind,
) -> bool {
    if Isolate::force_slow_path(isolate) {
        return false;
    }
    let mut array = DirectHandle_JSArray::new();
    IsJSArrayWithExtensibleFastElements(isolate, receiver, kind, &raw mut array)
        && IsJSArrayFastElementMovingAllowed(isolate, array.op_deref())
        && !JSArray::HasReadOnlyLength(array)
}

pub unsafe fn GenericArrayShift(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    length: f64,
) -> Tagged_Object {
    // 4. Let first be ? Get(O, "0").
    let mut first = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::GetElement(isolate, DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver), 0)
        .To_Object_DirectHandle_Object_ptr(&raw mut first)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let for_with_handle_isolate = isolate;
    let mut k: f64 = 1.0;
    let mut should_exit: bool = !(k < length);
    let mut for_with_handle_limit: f64 = k + 1024.0;
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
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
                let isolate___2 = isolate;
                if !Maybe_bool::To(&JSReceiver::HasPropertyOrElement(isolate, receiver, from), &raw mut from_present) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
                    );
                }
                // d. If fromPresent is true, then.
                if from_present {
                    // i. Let fromVal be ? Get(O, from).
                    let mut from_val = DirectHandle_Object::new();
                    let isolate___3 = isolate;
                    if !Object::GetPropertyOrElement(
                        isolate,
                        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                        from,
                    )
                    .To_Object_DirectHandle_Object_ptr(&raw mut from_val)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
                        );
                    }
                    let isolate___4 = isolate;
                    if Object::SetPropertyOrElement(
                        isolate,
                        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                        to,
                        from_val,
                        Just_ShouldThrow_148(kThrowOnError),
                        store_origin::kMaybeKeyed,
                    )
                    .IsEmpty()
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                        );
                    }
                } else if JSReceiver::DeletePropertyOrElement(isolate, receiver, to, language_mode::kStrict).IsEmpty() {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
                k = k + 1.0;
            }
        }
        for_with_handle_limit += 1024.0;
    }
    // 7. Perform ? DeletePropertyOrThrow(O, ! ToString(len-1)).
    let new_length_key = PropertyKey::new(isolate, length - 1.0);
    if JSReceiver::DeletePropertyOrElement(isolate, receiver, new_length_key, language_mode::kStrict).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let isolate___5 = isolate;
    if SetLengthProperty(isolate, receiver, rt::f64_to_usize(length - 1.0)).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    // 9. Return first.
    first.op_deref()
}

impl CppBuiltin {
    pub unsafe fn ArrayShift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayShift(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayShift(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut kind: ElementsKind = 0;
    if CanUseFastArrayModification(
        isolate,
        DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        &raw mut kind,
    ) {
        let array = DirectHandle_JSArray::new_JSArray(Cast_JSArray_JSAny_Handle(
            BuiltinArguments::receiver(&raw const args),
            SourceLocation::CurrentIfDebug(),
        ));
        let this_1 = ElementsAccessor::ForKind(kind);
        return ((**(this_1 as *const *const ElementsAccessor_vtable)).Shift)(this_1, isolate, rt::same_bytes(array));
    }
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args), std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    let isolate___2 = isolate;
    if !Maybe_usize::To(&GetLengthProperty(isolate, receiver), &raw mut length) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 3. If len is zero, then.
    if length == 0 {
        let isolate___3 = isolate;
        if SetLengthProperty(isolate, receiver, length).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        // b. Return undefined.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    GenericArrayShift(isolate, receiver, length as f64)
}

impl CppBuiltin {
    pub unsafe fn ArrayUnshift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayUnshift(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayUnshift(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array = DirectHandle_JSArray::new_JSArray(Cast_JSArray_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    MatchArrayElementsKindToArguments(isolate, array, &raw mut args, 1, args.length().wrapping_sub(1));
    let to_add: i32 = args.length().wrapping_sub(1);
    if to_add == 0 {
        return JSArray::length(array.op_arrow().op_arrow().op_arrow()).base;
    }
    let accessor = JSObject::GetElementsAccessor(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
    let mut new_length: u32 = 0;
    let isolate__ = isolate;
    if !Maybe_u32::To(
        &((**(accessor as *const *const ElementsAccessor_vtable)).Unshift)(
            accessor,
            isolate,
            rt::same_bytes(array),
            &raw mut args,
            to_add as u32,
        ),
        &raw mut new_length,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(new_length as i32).base)
}

// *
// A simple visitor visits every element of Array's.
// The backend storage can be a fixed array for fast elements case,
// or a dictionary for sparse array. Since Dictionary is a subtype
// of FixedArray, the class can be used by both fast and slow cases.
// The second parameter of the constructor, fast_elements, specifies
// whether the storage is a FixedArray or Dictionary.
//
// An index limit is used to deal with the situation that a result array
// length overflows 32-bit non-negative integer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConcatVisitor {
    pub isolate_: *mut Isolate,
    pub storage_: Handle_7954,
    // Index after last seen index. Always less than or equal to
    // JSArray::kMaxArrayLength.
    pub index_offset_: u32,
    pub bit_field_: u32,
}

impl rt::Destroy for ArrayConcatVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConcatVisitor) { ArrayConcatVisitor::dtor(this) }
}

impl ArrayConcatVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, storage: DirectHandle_bfd9, fast_elements: bool) -> Self {
        Self {
            isolate_: isolate,
            storage_: GlobalHandles::Create_80ae(Isolate::global_handles(isolate), storage.op_deref()),
            index_offset_: 0,
            bit_field_: BitField_bool_0_1::encode(fast_elements)
                | BitField_bool_1_1::encode(false)
                | BitField_bool_2_1::encode(IsFixedArray_Tagged_HeapObject(storage.op_deref().base))
                | BitField_bool_3_1::encode(
                    IsFixedArray_Tagged_HeapObject(storage.op_deref().base)
                        || (!IsCustomElementsReceiverMap(HeapObject::map(
                            storage.op_arrow().op_arrow().base.op_arrow(),
                        )) && !IsJSTypedArray_Tagged_HeapObject(storage.op_deref().base)),
                ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::clear_storage(this); }

    #[inline]
    pub unsafe fn visit(this: *mut Self, i: u32, elm: DirectHandle_Object) -> bool {
        let index: u32 = (*this).index_offset_.wrapping_add(i);
        // Note we use >=kMaxArrayLength instead of the more appropriate
        // >kMaxArrayIndex here due to overflowing arithmetic and
        // increase_index_offset.
        if i >= JSArray::kMaxArrayLength.wrapping_sub((*this).index_offset_) {
            Self::set_exceeds_array_limit(this, true);
            // Exception hasn't been thrown at this point. Return true to
            // break out, and caller will throw. !visit would imply that
            // there is already an exception.
            return true;
        }
        if !Self::is_fixed_array(this) {
            if JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
                (*this).isolate_,
                direct_handle_JSReceiver_Handle(Cast_JSReceiver_7a44(
                    (*this).storage_,
                    SourceLocation::CurrentIfDebug(),
                )),
                PropertyKey::new((*this).isolate_, index as f64),
                elm,
                Just_ShouldThrow_148(kThrowOnError),
            )
            .IsEmpty()
            {
                return false;
            }
            return true;
        }
        if Self::fast_elements(this) {
            if index
                < *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*Self::storage_fixed_array(this).op_arrow().op_arrow().op_arrow()).base.base,
                ))
            {
                TaggedArrayBase_FixedArray_Object::set(
                    Self::storage_fixed_array(this).op_arrow().op_arrow().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    index,
                    elm.op_deref(),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                return true;
            }
            // Our initial estimate of length was foiled, possibly by
            // getters on the arrays increasing the length of later arrays
            // during iteration.
            // This shouldn't happen in anything but pathological cases.
            Self::SetDictionaryMode(this);
        }
        let dict = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
            Cast_NumberDictionary_855e((*this).storage_.op_deref(), SourceLocation::CurrentIfDebug()),
            (*this).isolate_,
        );
        // The object holding this backing store has just been allocated, so
        // it cannot yet be used as a prototype.
        let not_a_prototype_holder = DirectHandle_JSObject::new();
        let result = NumberDictionary::Set_DirectHandle(
            (*this).isolate_,
            dict,
            index,
            elm,
            not_a_prototype_holder,
            PropertyDetails::Empty(property_cell_type::kNoCell),
        );
        if !result.is_identical_to_NumberDictionary(dict) {
            // Dictionary needed to grow.
            Self::clear_storage(this);
            Self::set_storage(this, Tagged_FixedArray::new_NumberDictionary(result.op_deref()));
        }
        true
    }

    #[inline]
    pub unsafe fn index_offset(this: *const Self) -> u32 { (*this).index_offset_ }

    #[inline]
    pub unsafe fn increase_index_offset(this: *mut Self, delta: u32) {
        if JSArray::kMaxArrayLength.wrapping_sub((*this).index_offset_) < delta {
            (*this).index_offset_ = JSArray::kMaxArrayLength;
        } else {
            (*this).index_offset_ = (*this).index_offset_.wrapping_add(delta);
        }
        // If the initial length estimate was off (see special case in visit()),
        // but the array blowing the limit didn't contain elements beyond the
        // provided-for index range, go to dictionary mode now.
        if Self::fast_elements(this)
            && (*this).index_offset_
                > *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    Cast_FixedArrayBase_0e77((*this).storage_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
        {
            Self::SetDictionaryMode(this);
        }
    }

    #[inline]
    pub unsafe fn exceeds_array_limit(this: *const Self) -> bool { BitField_bool_1_1::decode((*this).bit_field_) }

    #[inline]
    pub unsafe fn ToArray(this: *mut Self) -> DirectHandle_JSArray {
        let array = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
            Isolate::factory((*this).isolate_),
            0,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        let length = DirectHandle_Number::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            (*this).index_offset_ as f64,
        ));
        let map = JSObject::GetElementsTransitionMap(
            (*this).isolate_,
            DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
            if Self::fast_elements(this) { HOLEY_ELEMENTS } else { DICTIONARY_ELEMENTS },
        );
        let raw: Tagged_JSArray = array.op_deref();
        JSArray::set_length_Tagged_Number(raw.op_arrow(), length.op_deref(), UPDATE_WRITE_BARRIER);
        JSObject::set_elements(
            raw.op_arrow() as *mut JSObject,
            Tagged_FixedArrayBase::new_FixedArray(Self::storage_fixed_array(this).op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        HeapObject::set_map_Isolate(
            &raw mut (*raw.op_arrow()).base.base.base,
            (*this).isolate_,
            map.op_deref(),
            kReleaseStore,
        );
        array
    }

    #[inline]
    pub unsafe fn ToJSReceiver(this: *mut Self) -> MaybeDirectHandle_JSReceiver {
        let result = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_7a44(
            (*this).storage_,
            SourceLocation::CurrentIfDebug(),
        ));
        let length = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            (*this).index_offset_ as f64,
        ));
        if Object::SetProperty_Isolate_ptr(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(result),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory)),
            length,
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(result)
    }

    #[inline]
    pub unsafe fn has_simple_elements(this: *const Self) -> bool { BitField_bool_3_1::decode((*this).bit_field_) }

    // Convert storage to dictionary mode.
    #[inline]
    pub unsafe fn SetDictionaryMode(this: *mut Self) {
        let current_storage = Self::storage_fixed_array(this);
        let current_length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*current_storage.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let mut slow_storage =
            DirectHandle_NumberDictionary::new_NumberDictionary(HashTable_NumberDictionary_b611::New_Isolate(
                (*this).isolate_,
                current_length,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let for_with_handle_isolate = (*this).isolate_;
        let mut i: u32 = 0;
        let mut should_exit: bool = i >= current_length;
        let mut for_with_handle_limit: u32 = i.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let mut loop_scope = HandleScope::new(for_with_handle_isolate);
                let _loop_scope = rt::guard(&raw mut loop_scope);
                while i < current_length
                    && (i < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    let element = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                        TaggedArrayBase_FixedArray_Object::get(
                            current_storage.op_arrow().op_arrow().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        (*this).isolate_,
                    );
                    if !IsTheHole(element.op_deref()) {
                        // The object holding this backing store has just been allocated, so
                        // it cannot yet be used as a prototype.
                        let not_a_prototype_holder = DirectHandle_JSObject::new();
                        let new_storage = NumberDictionary::Set_DirectHandle(
                            (*this).isolate_,
                            slow_storage,
                            i,
                            element,
                            not_a_prototype_holder,
                            PropertyDetails::Empty(property_cell_type::kNoCell),
                        );
                        if !new_storage.is_identical_to_NumberDictionary(slow_storage) {
                            slow_storage = HandleScope::CloseAndEscape_NumberDictionary_DirectHandle(
                                &raw mut loop_scope,
                                new_storage,
                            );
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
        Self::clear_storage(this);
        Self::set_storage(this, Tagged_FixedArray::new_NumberDictionary(slow_storage.op_deref()));
        Self::set_fast_elements(this, false);
    }

    #[inline]
    pub unsafe fn clear_storage(this: *mut Self) { GlobalHandles::Destroy((*this).storage_.base.location()); }

    #[inline]
    pub unsafe fn set_storage(this: *mut Self, storage: Tagged_FixedArray) {
        (*this).storage_ = Handle_7954::new_FixedArray(GlobalHandles::Create_FixedArray(
            Isolate::global_handles((*this).isolate_),
            storage,
        ));
    }

    #[inline]
    pub unsafe fn fast_elements(this: *const Self) -> bool { BitField_bool_0_1::decode((*this).bit_field_) }

    #[inline]
    pub unsafe fn set_fast_elements(this: *mut Self, fast: bool) {
        (*this).bit_field_ = BitField_bool_0_1::update((*this).bit_field_, fast);
    }

    #[inline]
    pub unsafe fn set_exceeds_array_limit(this: *mut Self, exceeds: bool) {
        (*this).bit_field_ = BitField_bool_1_1::update((*this).bit_field_, exceeds);
    }

    #[inline]
    pub unsafe fn is_fixed_array(this: *const Self) -> bool { BitField_bool_2_1::decode((*this).bit_field_) }

    #[inline]
    pub unsafe fn storage_fixed_array(this: *mut Self) -> DirectHandle_FixedArray {
        DirectHandle_FixedArray::new_FixedArray(Cast_FixedArray_93b9(
            (*this).storage_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

pub unsafe fn EstimateElementCount(isolate: *mut Isolate, array: DirectHandle_JSArray) -> u32 {
    let length: u32 =
        rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow())));
    let mut element_count: i32 = 0;
    match JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject) {
        PACKED_SMI_ELEMENTS
        | HOLEY_SMI_ELEMENTS
        | PACKED_ELEMENTS
        | PACKED_FROZEN_ELEMENTS
        | PACKED_SEALED_ELEMENTS
        | PACKED_NONEXTENSIBLE_ELEMENTS
        | HOLEY_FROZEN_ELEMENTS
        | HOLEY_SEALED_ELEMENTS
        | HOLEY_NONEXTENSIBLE_ELEMENTS
        | HOLEY_ELEMENTS => {
            // Fast elements can't have lengths that are not representable by
            // a 32-bit signed integer.
            let fast_length = length as i32;
            let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..fast_length {
                if !IsTheHole(TaggedArrayBase_FixedArray_Object::get(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                )) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS => 'switch: {
            // Fast elements can't have lengths that are not representable by
            // a 32-bit signed integer.
            let fast_length = length as i32;
            if IsFixedArray_Tagged_HeapObject(
                JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject).base,
            ) {
                break 'switch;
            }
            let elements = Cast_FixedDoubleArray_e8c4(
                JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..fast_length {
                if !FixedDoubleArray::is_the_hole(elements.op_arrow(), i as u32) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        DICTIONARY_ELEMENTS => {
            let dictionary = Cast_NumberDictionary_16ea(
                JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            );
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base);
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key = HashTable_NumberDictionary_b611::KeyAt(&raw mut (*dictionary.op_arrow()).base.base, i);
                if HashTable_NumberDictionary_b611::IsKey(roots, key) {
                    element_count = element_count.wrapping_add(1);
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
        UINT8_ELEMENTS
        | INT8_ELEMENTS
        | UINT16_ELEMENTS
        | INT16_ELEMENTS
        | UINT32_ELEMENTS
        | INT32_ELEMENTS
        | BIGUINT64_ELEMENTS
        | BIGINT64_ELEMENTS
        | UINT8_CLAMPED_ELEMENTS
        | FLOAT32_ELEMENTS
        | FLOAT64_ELEMENTS
        | FLOAT16_ELEMENTS
        | RAB_GSAB_UINT8_ELEMENTS
        | RAB_GSAB_INT8_ELEMENTS
        | RAB_GSAB_UINT16_ELEMENTS
        | RAB_GSAB_INT16_ELEMENTS
        | RAB_GSAB_UINT32_ELEMENTS
        | RAB_GSAB_INT32_ELEMENTS
        | RAB_GSAB_BIGUINT64_ELEMENTS
        | RAB_GSAB_BIGINT64_ELEMENTS
        | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | RAB_GSAB_FLOAT32_ELEMENTS
        | RAB_GSAB_FLOAT64_ELEMENTS
        | RAB_GSAB_FLOAT16_ELEMENTS => {
            // External arrays are always dense.
            return length;
        }
        NO_ELEMENTS => return 0,
        FAST_SLOPPY_ARGUMENTS_ELEMENTS
        | SLOW_SLOPPY_ARGUMENTS_ELEMENTS
        | FAST_STRING_WRAPPER_ELEMENTS
        | SLOW_STRING_WRAPPER_ELEMENTS
        | WASM_ARRAY_ELEMENTS => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    // As an estimate, we assume that the prototype doesn't contain any
    // inherited elements.
    element_count as u32
}

pub unsafe fn CollectElementIndices(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    range: u32,
    indices: *mut vector_u32,
) {
    let kind = JSObject::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
    match kind {
        PACKED_SMI_ELEMENTS
        | PACKED_ELEMENTS
        | PACKED_FROZEN_ELEMENTS
        | PACKED_SEALED_ELEMENTS
        | PACKED_NONEXTENSIBLE_ELEMENTS
        | HOLEY_SMI_ELEMENTS
        | HOLEY_FROZEN_ELEMENTS
        | HOLEY_SEALED_ELEMENTS
        | HOLEY_NONEXTENSIBLE_ELEMENTS
        | HOLEY_ELEMENTS => {
            let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                JSObject::elements(object.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let mut length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*elements.op_arrow()).base.base,
            ));
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !IsTheHole(TaggedArrayBase_FixedArray_Object::get(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                )) {
                    vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const i);
                }
                i = i.wrapping_add(1);
            }
        }
        HOLEY_DOUBLE_ELEMENTS | PACKED_DOUBLE_ELEMENTS => 'switch: {
            if IsFixedArray_Tagged_HeapObject(JSObject::elements(object.op_arrow().op_arrow().op_arrow()).base) {
                break 'switch;
            }
            let elements = DirectHandle_FixedDoubleArray::new(
                Cast_FixedDoubleArray_e8c4(
                    JSObject::elements(object.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*elements.op_arrow().op_arrow().op_arrow()).base.base,
            ));
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !FixedDoubleArray::is_the_hole(elements.op_arrow().op_arrow().op_arrow(), i) {
                    vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const i);
                }
                i = i.wrapping_add(1);
            }
        }
        DICTIONARY_ELEMENTS => {
            let dict = Cast_NumberDictionary_16ea(
                JSObject::elements(object.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let capacity = HashTableBase::Capacity(&raw const (*dict.op_arrow()).base.base.base);
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let for_with_handle_isolate = isolate;
            let mut j: u32 = 0;
            let mut should_exit: bool = j >= capacity;
            let mut for_with_handle_limit: u32 = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
                    while j < capacity
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        'next: {
                            let k = HashTable_NumberDictionary_b611::KeyAt(
                                &raw mut (*dict.op_arrow()).base.base,
                                InternalIndex::new(j as usize),
                            );
                            if !HashTable_NumberDictionary_b611::IsKey(roots, k) {
                                break 'next;
                            }
                            let index: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Object(k));
                            if index < range {
                                vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const index);
                            }
                        }
                        j = j.wrapping_add(1);
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        UINT8_ELEMENTS
        | INT8_ELEMENTS
        | UINT16_ELEMENTS
        | INT16_ELEMENTS
        | UINT32_ELEMENTS
        | INT32_ELEMENTS
        | BIGUINT64_ELEMENTS
        | BIGINT64_ELEMENTS
        | UINT8_CLAMPED_ELEMENTS
        | FLOAT32_ELEMENTS
        | FLOAT64_ELEMENTS
        | FLOAT16_ELEMENTS
        | RAB_GSAB_UINT8_ELEMENTS
        | RAB_GSAB_INT8_ELEMENTS
        | RAB_GSAB_UINT16_ELEMENTS
        | RAB_GSAB_INT16_ELEMENTS
        | RAB_GSAB_UINT32_ELEMENTS
        | RAB_GSAB_INT32_ELEMENTS
        | RAB_GSAB_BIGUINT64_ELEMENTS
        | RAB_GSAB_BIGINT64_ELEMENTS
        | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | RAB_GSAB_FLOAT32_ELEMENTS
        | RAB_GSAB_FLOAT64_ELEMENTS
        | RAB_GSAB_FLOAT16_ELEMENTS => {
            let mut length = JSTypedArray::GetLength(
                Cast_JSTypedArray_4349(object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            );
            if range as usize <= length {
                length = range as usize;
                // We will add all indices, so we might as well clear it first
                // and avoid duplicates.
                vector_u32::clear(indices);
            }
            let mut i: u32 = 0;
            while (i as usize) < length {
                vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const i);
                i = i.wrapping_add(1);
            }
            if length == range as usize {
                return;
            }
        }
        FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            let elements = JSObject::elements(object.op_arrow().op_arrow().op_arrow());
            let raw_object: Tagged_JSObject = object.op_deref();
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
            let mut i: u32 = 0;
            while i < range {
                if ((**(accessor as *const *const ElementsAccessor_vtable)).HasElement)(
                    accessor,
                    isolate,
                    rt::same_bytes(raw_object),
                    i,
                    rt::same_bytes(elements),
                    ALL_PROPERTIES,
                ) {
                    vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const i);
                }
                i = i.wrapping_add(1);
            }
        }
        FAST_STRING_WRAPPER_ELEMENTS | SLOW_STRING_WRAPPER_ELEMENTS => {
            let js_value = Cast_f15d(object, SourceLocation::CurrentIfDebug());
            let string = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__JSAny_Tagged(
                    JSPrimitiveWrapper::value(js_value.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut length = String_::length(string.op_arrow().op_arrow().op_arrow());
            let mut i: u32 = 0;
            let limit: u32 = length.min(range);
            while i < limit {
                vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const i);
                i = i.wrapping_add(1);
            }
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
            while i < range {
                if ElementsAccessor::HasElement(accessor, isolate, object.op_deref(), i, ALL_PROPERTIES) {
                    vector_u32::__Cr_push_back_u32_ref_333f9(indices, &raw const i);
                }
                i = i.wrapping_add(1);
            }
        }
        WASM_ARRAY_ELEMENTS => {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        NO_ELEMENTS => {}
        _ => {}
    }
    rt::local!(iter, PrototypeIterator);
    PrototypeIterator::ctor_DirectHandle_JSReceiver(
        iter,
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
        kStartAtPrototype,
        PrototypeIterator::END_AT_NULL,
    );
    if !PrototypeIterator::IsAtEnd(iter) {
        // The prototype will usually have no inherited element indices,
        // but we have to check.
        // Casting to JSObject is safe because we ran {HasOnlySimpleElements} on
        // the receiver before, which checks the prototype chain.
        CollectElementIndices(
            isolate,
            PrototypeIterator::GetCurrent_JSObject_PrototypeIterator_ref(iter),
            range,
            indices,
        );
    }
}

pub unsafe fn IterateElementsSlow(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    length: u32,
    visitor: *mut ArrayConcatVisitor,
) -> bool {
    let for_with_handle_isolate = isolate;
    let mut i: u32 = 0;
    let mut should_exit: bool = i >= length;
    let mut for_with_handle_limit: u32 = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
            while i < length
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let maybe = JSReceiver::HasElement(isolate, receiver, i);
                if maybe.IsNothing() {
                    return false;
                }
                if Maybe_bool::FromJust_const(&raw const maybe) {
                    let mut element_value = DirectHandle_Object::new();
                    if !JSReceiver::GetElement(isolate, receiver, i)
                        .To_Object_DirectHandle_Object_ptr(&raw mut element_value)
                    {
                        return false;
                    }
                    if !ArrayConcatVisitor::visit(visitor, i, element_value) {
                        return false;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    ArrayConcatVisitor::increase_index_offset(visitor, length);
    true
}

// *
// A helper function that visits "array" elements of a JSReceiver in numerical
// order.
//
// The visitor argument called for each existing element in the array
// with the element index and the element's value.
// Afterwards it increments the base-index of the visitor by the array
// length.
// Returns false if any access threw an exception, otherwise true.
pub unsafe fn IterateElements(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    visitor: *mut ArrayConcatVisitor,
) -> bool {
    let mut length: u32 = 0;
    if IsJSArray_Tagged_HeapObject(receiver.op_deref().base) {
        let array = Cast_JSArray_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
        length =
            rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow())));
    } else {
        let mut val = DirectHandle_Object::new();
        if !Object::GetLengthFromArrayLike(isolate, receiver).To_Object(&raw mut val) {
            return false;
        }
        if ArrayConcatVisitor::index_offset(visitor) as f64 + Object::NumberValue_Tagged_Object(val.op_deref())
            > kMaxSafeInteger
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kInvalidArrayLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // TODO(caitp): Support larger element indexes (up to 2^53-1).
        if !Object::ToUint32(val.op_deref(), &raw mut length) {
            length = 0;
        }
        // TODO(cbruni): handle other element kind as well
        return IterateElementsSlow(isolate, receiver, length, visitor);
    }
    if !ArrayConcatVisitor::has_simple_elements(visitor) || !HasOnlySimpleElements(isolate, receiver.op_deref()) {
        return IterateElementsSlow(isolate, receiver, length, visitor);
    }
    let array = Cast_JSArray_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
    match JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject) {
        PACKED_SMI_ELEMENTS
        | PACKED_ELEMENTS
        | PACKED_FROZEN_ELEMENTS
        | PACKED_SEALED_ELEMENTS
        | PACKED_NONEXTENSIBLE_ELEMENTS
        | HOLEY_SMI_ELEMENTS
        | HOLEY_FROZEN_ELEMENTS
        | HOLEY_SEALED_ELEMENTS
        | HOLEY_NONEXTENSIBLE_ELEMENTS
        | HOLEY_ELEMENTS => {
            // Disallow execution so the cached elements won't change mid execution.
            rt::local!(no_js, DisallowJavascriptExecution);
            DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
            let _no_js = rt::guard(no_js);
            // Run through the elements FixedArray and use HasElement and GetElement
            // to check the prototype for missing elements.
            let elements = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                Cast_FixedArray_FixedArrayBase_Tagged(
                    JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let for_with_handle_isolate = isolate;
            let mut j: u32 = 0;
            let mut should_exit: bool = j >= length;
            let mut for_with_handle_limit: u32 = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
                    while j < length
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let mut element_value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                            TaggedArrayBase_FixedArray_Object::get(
                                elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                j,
                            ),
                            isolate,
                        );
                        if !IsTheHole(element_value.op_deref()) {
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        } else {
                            let maybe = JSReceiver::HasElement(
                                isolate,
                                DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                                j,
                            );
                            if maybe.IsNothing() {
                                return false;
                            }
                            if Maybe_bool::FromJust_const(&raw const maybe) {
                                if !JSReceiver::GetElement(
                                    isolate,
                                    DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                                    j,
                                )
                                .To_Object_DirectHandle_Object_ptr(&raw mut element_value)
                                {
                                    return false;
                                }
                                if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                    return false;
                                }
                            }
                        }
                        j = j.wrapping_add(1);
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        HOLEY_DOUBLE_ELEMENTS | PACKED_DOUBLE_ELEMENTS => 'switch: {
            // Disallow execution so the cached elements won't change mid execution.
            rt::local!(no_js, DisallowJavascriptExecution);
            DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
            let _no_js_2 = rt::guard(no_js);
            // Empty array is FixedArray but not FixedDoubleArray.
            if length == 0 {
                break 'switch;
            }
            // Run through the elements FixedArray and use HasElement and GetElement
            // to check the prototype for missing elements.
            if IsFixedArray_Tagged_HeapObject(
                JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject).base,
            ) {
                break 'switch;
            }
            let elements = DirectHandle_FixedDoubleArray::new(
                Cast_FixedDoubleArray_e8c4(
                    JSObject::elements(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let for_with_handle_isolate = isolate;
            let mut j: u32 = 0;
            let mut should_exit: bool = j >= length;
            let mut for_with_handle_limit: u32 = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope_2 = rt::scoped(HandleScope::new(for_with_handle_isolate));
                    while j < length
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        if FixedDoubleArray::is_the_hole(elements.op_arrow().op_arrow().op_arrow(), j) {
                            let maybe = JSReceiver::HasElement(
                                isolate,
                                DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                                j,
                            );
                            if maybe.IsNothing() {
                                return false;
                            }
                            if Maybe_bool::FromJust_const(&raw const maybe) {
                                // Call GetElement on array, not its prototype, or getters won't
                                // have the correct receiver.
                                let mut element_value = DirectHandle_Object::new();
                                if !JSReceiver::GetElement(
                                    isolate,
                                    DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                                    j,
                                )
                                .To_Object_DirectHandle_Object_ptr(&raw mut element_value)
                                {
                                    return false;
                                }
                                if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                    return false;
                                }
                            }
                        } else if FixedDoubleArray::is_undefined(elements.op_arrow().op_arrow().op_arrow(), j) {
                            let mut element_value =
                                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                ));
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        } else {
                            let double_value =
                                FixedDoubleArray::get_scalar(elements.op_arrow().op_arrow().op_arrow(), j);
                            let mut element_value = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                double_value,
                            ));
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        }
                        j = j.wrapping_add(1);
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        DICTIONARY_ELEMENTS => {
            // Disallow execution so the cached dictionary won't change mid execution.
            rt::local!(no_js, DisallowJavascriptExecution);
            DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
            let _no_js_3 = rt::guard(no_js);
            let dict = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
                JSObject::element_dictionary(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
                isolate,
            );
            let mut indices = vector_u32::new();
            let _indices = rt::guard(&raw mut indices);
            vector_u32::reserve(
                &raw mut indices,
                (HashTableBase::Capacity(&raw const (*dict.op_arrow().op_arrow().op_arrow()).base.base.base) / 2)
                    as usize,
            );
            // Collect all indices in the object and the prototypes less
            // than length. This might introduce duplicates in the indices list.
            CollectElementIndices(
                isolate,
                DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
                length,
                &raw mut indices,
            );
            sort___wrap_iter_u32_ptr(vector_u32::begin(&raw mut indices), vector_u32::end(&raw mut indices));
            let n = vector_u32::size(&raw const indices);
            let for_with_handle_isolate = isolate;
            let mut j: usize = 0;
            let mut should_exit: bool = j >= n;
            let mut for_with_handle_limit: usize = j.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope_3 = rt::scoped(HandleScope::new(for_with_handle_isolate));
                    while j < n
                        && (j < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let mut index = *vector_u32::op_index(&raw mut indices, j);
                        let mut element = DirectHandle_Object::new();
                        if !JSReceiver::GetElement(
                            isolate,
                            DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                            index,
                        )
                        .To_Object_DirectHandle_Object_ptr(&raw mut element)
                        {
                            return false;
                        }
                        if !ArrayConcatVisitor::visit(visitor, index, element) {
                            return false;
                        }
                        // Skip to next different index (i.e., omit duplicates).
                        loop {
                            j = j.wrapping_add(1);
                            if !(j < n && *vector_u32::op_index(&raw mut indices, j) == index) {
                                break;
                            }
                        }
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            let for_with_handle_isolate = isolate;
            let mut index: u32 = 0;
            let mut should_exit: bool = index >= length;
            let mut for_with_handle_limit: u32 = index.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope_4 = rt::scoped(HandleScope::new(for_with_handle_isolate));
                    while index < length
                        && (index < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let mut element = DirectHandle_Object::new();
                        if !JSReceiver::GetElement(
                            isolate,
                            DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(array),
                            index,
                        )
                        .To_Object_DirectHandle_Object_ptr(&raw mut element)
                        {
                            return false;
                        }
                        if !ArrayConcatVisitor::visit(visitor, index, element) {
                            return false;
                        }
                        index = index.wrapping_add(1);
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
        }
        WASM_ARRAY_ELEMENTS => {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        NO_ELEMENTS => {}
        UINT8_ELEMENTS
        | INT8_ELEMENTS
        | UINT16_ELEMENTS
        | INT16_ELEMENTS
        | UINT32_ELEMENTS
        | INT32_ELEMENTS
        | BIGUINT64_ELEMENTS
        | BIGINT64_ELEMENTS
        | UINT8_CLAMPED_ELEMENTS
        | FLOAT32_ELEMENTS
        | FLOAT64_ELEMENTS
        | FLOAT16_ELEMENTS
        | RAB_GSAB_UINT8_ELEMENTS
        | RAB_GSAB_INT8_ELEMENTS
        | RAB_GSAB_UINT16_ELEMENTS
        | RAB_GSAB_INT16_ELEMENTS
        | RAB_GSAB_UINT32_ELEMENTS
        | RAB_GSAB_INT32_ELEMENTS
        | RAB_GSAB_BIGUINT64_ELEMENTS
        | RAB_GSAB_BIGINT64_ELEMENTS
        | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | RAB_GSAB_FLOAT32_ELEMENTS
        | RAB_GSAB_FLOAT64_ELEMENTS
        | RAB_GSAB_FLOAT16_ELEMENTS
        | FAST_STRING_WRAPPER_ELEMENTS
        | SLOW_STRING_WRAPPER_ELEMENTS => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    ArrayConcatVisitor::increase_index_offset(visitor, length);
    true
}

pub unsafe fn IsConcatSpreadable(isolate: *mut Isolate, obj: DirectHandle_Object) -> Maybe_bool {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle_JSReceiver::new();
    if !TryCast_JSReceiver_Object_DirectHandle(obj, &raw mut receiver) {
        return Just_bool_148(false);
    }
    if !Protectors::IsIsConcatSpreadableLookupChainIntact(isolate)
        || JSReceiver::HasProxyInPrototype(receiver.op_arrow().op_arrow().op_arrow(), isolate)
    {
        // Slow path if @@isConcatSpreadable has been used.
        let key = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::is_concat_spreadable_symbol(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        let mut value = DirectHandle_Object::new();
        let maybeValue = Runtime::GetObjectProperty(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key),
            DirectHandle_JSAny::new(),
            std::ptr::null_mut::<bool>(),
        );
        if !maybeValue.ToHandle_Object(&raw mut value) {
            return Nothing_bool();
        }
        if !IsUndefined(value.op_deref()) {
            return Just_bool_148(Object::BooleanValue_Isolate(value.op_deref(), isolate));
        }
    }
    Object::IsArray(DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver))
}

pub unsafe fn Slow_ArrayConcat(
    args: *mut BuiltinArguments,
    species: DirectHandle_Object,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let argument_count: i32 = (*args).length();
    let is_array_species: bool =
        species.op_deref().base.op_eq_1_usize(Context::array_function(Isolate::context(isolate).op_arrow()).base.base);
    let mut kind: ElementsKind = PACKED_SMI_ELEMENTS;
    let mut estimate_result_length: u32 = 0;
    let mut estimate_nof: u32 = 0;
    let for_with_handle_isolate = isolate;
    let mut i: i32 = 0;
    let mut should_exit: bool = i >= argument_count;
    let mut for_with_handle_limit: i32 = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
            while i < argument_count
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let obj = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(args, i));
                let mut length_estimate: u32 = 0;
                let mut element_estimate: u32 = 0;
                if IsJSArray(obj.op_deref()) {
                    let array = Cast_JSArray_Object_DirectHandle(obj, SourceLocation::CurrentIfDebug());
                    length_estimate = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
                        array.op_arrow().op_arrow().op_arrow(),
                    )));
                    if length_estimate != 0 {
                        let mut array_kind = GetPackedElementsKind(JSObject::GetElementsKind(
                            array.op_arrow().op_arrow().op_arrow() as *const JSObject,
                        ));
                        if IsAnyNonextensibleElementsKind(array_kind) {
                            array_kind = PACKED_ELEMENTS;
                        }
                        kind = GetMoreGeneralElementsKind(kind, array_kind);
                    }
                    element_estimate = EstimateElementCount(isolate, array);
                } else {
                    if IsHeapObject(obj.op_deref()) {
                        kind = GetMoreGeneralElementsKind(
                            kind,
                            if IsNumber(obj.op_deref()) { PACKED_DOUBLE_ELEMENTS } else { PACKED_ELEMENTS },
                        );
                    }
                    length_estimate = 1;
                    element_estimate = 1;
                }
                // Avoid overflows by capping at kMaxArrayLength.
                if JSArray::kMaxArrayLength.wrapping_sub(estimate_result_length) < length_estimate {
                    estimate_result_length = JSArray::kMaxArrayLength;
                } else {
                    estimate_result_length = estimate_result_length.wrapping_add(length_estimate);
                }
                if JSArray::kMaxArrayLength.wrapping_sub(estimate_nof) < element_estimate {
                    estimate_nof = JSArray::kMaxArrayLength;
                } else {
                    estimate_nof = estimate_nof.wrapping_add(element_estimate);
                }
                i = i.wrapping_add(1);
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    // If estimated number of elements is more than half of length, a
    // fixed array (fast case) is more time and space-efficient than a
    // dictionary.
    let fast_case: bool = is_array_species
        && estimate_nof.wrapping_mul(2) >= estimate_result_length
        && Protectors::IsIsConcatSpreadableLookupChainIntact(isolate);
    if fast_case && kind == PACKED_DOUBLE_ELEMENTS {
        let mut storage = DirectHandle_FixedArrayBase::new_FixedArrayBase(FactoryBase_Factory::NewFixedDoubleArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            estimate_result_length,
            allocation_type::kYoung,
        ));
        let mut j: u32 = 0;
        let mut failure: bool = false;
        if estimate_result_length > 0 {
            let double_storage = Cast_FixedDoubleArray_f578(storage, SourceLocation::CurrentIfDebug());
            for i in 0..argument_count {
                let obj = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(args, i));
                if IsSmi_Tagged_Object(obj.op_deref()) {
                    FixedDoubleArray::set(
                        double_storage.op_arrow().op_arrow().op_arrow(),
                        j,
                        Smi::ToInt(obj.op_deref()) as f64,
                    );
                    j = j.wrapping_add(1);
                } else if IsNumber(obj.op_deref()) {
                    FixedDoubleArray::set(
                        double_storage.op_arrow().op_arrow().op_arrow(),
                        j,
                        Object::NumberValue_Tagged_Object(obj.op_deref()),
                    );
                    j = j.wrapping_add(1);
                } else {
                    let array = Cast_JSArray_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug());
                    let has_array_prototype = JSArray::HasArrayPrototype(array.op_arrow(), isolate);
                    let length: u32 =
                        rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow())));
                    match JSObject::GetElementsKind(array.op_arrow() as *const JSObject) {
                        HOLEY_DOUBLE_ELEMENTS | PACKED_DOUBLE_ELEMENTS => 'switch: {
                            // Empty array is FixedArray but not FixedDoubleArray.
                            if length == 0 {
                                break 'switch;
                            }
                            let elements = Cast_FixedDoubleArray_e8c4(
                                JSObject::elements(array.op_arrow() as *const JSObject),
                                SourceLocation::CurrentIfDebug(),
                            );
                            for k in 0..length {
                                let is_hole = FixedDoubleArray::is_the_hole(elements.op_arrow(), k);
                                if is_hole || FixedDoubleArray::is_undefined(elements.op_arrow(), k) {
                                    if has_array_prototype && Protectors::IsNoElementsIntact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = HOLEY_DOUBLE_ELEMENTS;
                                        if is_hole {
                                            FixedDoubleArray::set_the_hole(
                                                double_storage.op_arrow().op_arrow().op_arrow(),
                                                j,
                                            );
                                        } else {
                                            FixedDoubleArray::set_undefined(
                                                double_storage.op_arrow().op_arrow().op_arrow(),
                                                j,
                                            );
                                        }
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let double_value = FixedDoubleArray::get_scalar(elements.op_arrow(), k);
                                    FixedDoubleArray::set(
                                        double_storage.op_arrow().op_arrow().op_arrow(),
                                        j,
                                        double_value,
                                    );
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                        HOLEY_SMI_ELEMENTS | PACKED_SMI_ELEMENTS => {
                            let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
                            );
                            let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                                JSObject::elements(array.op_arrow() as *const JSObject),
                                SourceLocation::CurrentIfDebug(),
                            );
                            for k in 0..length {
                                let element = TaggedArrayBase_FixedArray_Object::get(
                                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                    k,
                                );
                                if element.base.op_eq_1_usize(the_hole.base) {
                                    if has_array_prototype && Protectors::IsNoElementsIntact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = HOLEY_DOUBLE_ELEMENTS;
                                        FixedDoubleArray::set_the_hole(
                                            double_storage.op_arrow().op_arrow().op_arrow(),
                                            j,
                                        );
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let int_value = Smi::ToInt(element);
                                    FixedDoubleArray::set(
                                        double_storage.op_arrow().op_arrow().op_arrow(),
                                        j,
                                        int_value as f64,
                                    );
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                        HOLEY_ELEMENTS
                        | HOLEY_FROZEN_ELEMENTS
                        | HOLEY_SEALED_ELEMENTS
                        | HOLEY_NONEXTENSIBLE_ELEMENTS
                        | PACKED_ELEMENTS
                        | PACKED_FROZEN_ELEMENTS
                        | PACKED_SEALED_ELEMENTS
                        | PACKED_NONEXTENSIBLE_ELEMENTS
                        | DICTIONARY_ELEMENTS
                        | NO_ELEMENTS => {}
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    }
                }
                if failure {
                    break;
                }
            }
        }
        if !failure {
            return Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewJSArrayWithElements_u32(
                    Isolate::factory(isolate),
                    storage,
                    kind,
                    j,
                    allocation_type::kYoung,
                )
                .op_deref()
                .base
                .base,
            );
        }
    }
    let mut storage = DirectHandle_bfd9::new();
    if fast_case {
        if estimate_result_length > FixedArray::kMaxLength {
            let isolate__ = isolate;
            return Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArrayLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // The backing storage array must have non-existing elements to preserve
        // holes across concat operations.
        storage = DirectHandle_bfd9::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            estimate_result_length,
            allocation_type::kYoung,
        ));
    } else if is_array_species {
        if !HashTable_NumberDictionary_b611::TryNew_Isolate(
            isolate,
            estimate_nof,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        )
        .To_7e3e(&raw mut storage)
        {
            let isolate___2 = isolate;
            return Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kInvalidArrayLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    } else {
        let length = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            isolate,
        );
        let mut storage_object = DirectHandle_JSReceiver::new();
        let isolate___3 = isolate;
        if !Execution::New_DirectHandle_Object(
            isolate,
            species,
            species,
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(&raw const length, 1),
            side_effect_type::kHasSideEffect,
        )
        .To_JSReceiver(&raw mut storage_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        storage = DirectHandle_bfd9::new_JSReceiver(storage_object);
    }
    let mut visitor = ArrayConcatVisitor::new(isolate, storage, fast_case);
    let _visitor = rt::guard(&raw mut visitor);
    for i in 0..argument_count {
        let obj = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(args, i));
        let spreadable = IsConcatSpreadable(isolate, obj);
        if spreadable.IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        if Maybe_bool::FromJust_const(&raw const spreadable) {
            let object = Cast_JSReceiver_Object_DirectHandle(obj, SourceLocation::CurrentIfDebug());
            if !IterateElements(isolate, object, &raw mut visitor) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
        } else {
            if !ArrayConcatVisitor::visit(&raw mut visitor, 0, obj) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            ArrayConcatVisitor::increase_index_offset(&raw mut visitor, 1);
        }
    }
    if ArrayConcatVisitor::exceeds_array_limit(&raw const visitor) {
        let isolate___4 = isolate;
        return Isolate::Throw(
            isolate___4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___4), message_template::kInvalidArrayLength)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_array_species {
        Tagged_Object::new_TaggedImpl_1_usize(ArrayConcatVisitor::ToArray(&raw mut visitor).op_deref().base.base)
    } else {
        let mut result__ = DirectHandle_JSReceiver::new();
        let isolate___5 = isolate;
        if !ArrayConcatVisitor::ToJSReceiver(&raw mut visitor).To_JSReceiver(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
    }
}

pub unsafe fn IsSimpleArray(isolate: *mut Isolate, obj: DirectHandle_JSArray) -> bool {
    let map = HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base.base);
    // If there is only the 'length' property we are fine.
    if Map::prototype(map.op_arrow()).base.base.op_eq_1_usize(
        Context::initial_array_prototype(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context)
            .base
            .base,
    ) && Map::NumberOfOwnDescriptors(map.op_arrow()) == 1
    {
        return true;
    }
    // TODO(cbruni): slower lookup for array subclasses and support slow
    // @@IsConcatSpreadable lookup.
    false
}

pub unsafe fn Fast_ArrayConcat(isolate: *mut Isolate, args: *mut BuiltinArguments) -> MaybeDirectHandle_JSArray {
    if !Protectors::IsIsConcatSpreadableLookupChainIntact(isolate) {
        return MaybeDirectHandle_JSArray::new();
    }
    // We shouldn't overflow when adding another len.
    let n_arguments: i32 = (*args).length();
    let mut result_len: u32 = 0;
    // Iterate through all the arguments performing checks
    // and calculating total length.
    for i in 0..n_arguments {
        let arg = BuiltinArguments::op_index(args, i);
        if !IsJSArray(arg) {
            return MaybeDirectHandle_JSArray::new();
        }
        if !HasOnlySimpleReceiverElements(isolate, Cast_JSObject_Object_Tagged(arg, SourceLocation::CurrentIfDebug())) {
            return MaybeDirectHandle_JSArray::new();
        }
        // TODO(cbruni): support fast concatenation of DICTIONARY_ELEMENTS.
        if !JSObject::HasFastElements(Cast_JSObject_Object_Tagged(arg, SourceLocation::CurrentIfDebug()).op_arrow()) {
            return MaybeDirectHandle_JSArray::new();
        }
        let array = DirectHandle_JSArray::new_Tagged_JSArray(
            Cast_JSArray_Object_Tagged(arg, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        if !IsSimpleArray(isolate, array) {
            return MaybeDirectHandle_JSArray::new();
        }
        // The Array length is guaranteed to be <= kHalfOfMaxInt thus we won't
        // overflow.
        result_len = result_len.wrapping_add(Smi::ToUInt(JSArray::length(array.op_arrow().op_arrow().op_arrow()).base));
        // Throw an Error if we overflow the FixedArray limits
        if PrimitiveArrayBase_FixedDoubleArray_f64::kMaxLength < result_len || FixedArray::kMaxLength < result_len {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArrayLength)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
    }
    MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(ElementsAccessor::Concat(
        isolate,
        args,
        n_arguments as u32,
        result_len,
    ))
}

impl CppBuiltin {
    pub unsafe fn ArrayConcat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayConcat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayConcat(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle_JSAny::new_JSAny(BuiltinArguments::receiver(&raw const args));
    let isolate__ = isolate;
    if !Object::ToObject_JSAny_Handle(
        isolate,
        BuiltinArguments::receiver(&raw const args),
        c"Array.prototype.concat".as_ptr(),
    )
    .To_JSAny(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let _set_receiver_value_scope = rt::scoped(JavaScriptArguments_ChangeValueScope::new(
        isolate,
        &raw mut args as *mut JavaScriptArguments,
        BuiltinArguments::kReceiverIndex,
        receiver.op_deref().base,
    ));
    let mut result_array = DirectHandle_JSArray::new();
    // Avoid a real species read to avoid extra lookups to the array constructor
    if IsJSArray(receiver.op_deref().base)
        && JSArray::HasArrayPrototype(
            Cast_JSArray_JSAny_DirectHandle(receiver, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            isolate,
        )
        && Protectors::IsArraySpeciesLookupChainIntact(isolate)
    {
        if Fast_ArrayConcat(isolate, &raw mut args).ToHandle_JSArray(&raw mut result_array) {
            return Tagged_Object::new_TaggedImpl_1_usize(result_array.op_deref().base.base);
        }
        if Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    // Reading @@species happens before anything else with a side effect, so
    // we can do it here to determine whether to take the fast path.
    let mut species = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !Object::ArraySpeciesConstructor(isolate, receiver).To_Object(&raw mut species) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if species.op_deref().base.op_eq_1_usize(Isolate::array_function(isolate).op_deref().base.base) {
        if Fast_ArrayConcat(isolate, &raw mut args).ToHandle_JSArray(&raw mut result_array) {
            return Tagged_Object::new_TaggedImpl_1_usize(result_array.op_deref().base.base);
        }
        if Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Slow_ArrayConcat(&raw mut args, species, isolate)
}
