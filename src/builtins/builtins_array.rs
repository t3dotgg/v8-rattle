// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array.cc

use crate::include::v8_callbacks::crash_key_size;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__math::abs::abs_f64;
use crate::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, base_kShift_185f4, base_kShift_26d4c,
    base_kShift_41d33, base_kShift_e82a8,
};
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    ShouldThrow, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kMaxSafeInteger, kMaxUInt32, kReleaseStore,
    kStartAtPrototype, kStartAtReceiver, kThrowOnError, language_mode, store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::execution::arguments::{Arguments, Arguments_ChangeValueScope};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Number, Handle, HandleScope, direct_handle, direct_handle_Smi,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    TryCast_JSArray_Object_DirectHandle, TryCast_JSReceiver_Object_DirectHandle, TryCast_Map_Object_Tagged,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{NumberDictionary, NumberDictionaryShape};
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
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, kMaxLength};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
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
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsHeapObject, IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{IsCustomElementsReceiverMap, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::property_details::{ALL_PROPERTIES, PropertyDetails, property_cell_type};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, Union_JSReceiver_2d8f, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;

#[inline]
pub unsafe fn IsJSArrayFastElementMovingAllowed(
    isolate: *mut Isolate,
    receiver: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
) -> bool {
    let context = *optional_Tagged_NativeContext::__Cr_value_35947(&mut JSReceiver::GetCreationContext(
        receiver.op_arrow() as *const JSReceiver,
    ));
    let map = HeapObject::map(receiver.op_arrow() as *const HeapObject);
    if Map::prototype(map.op_arrow())
        .base
        .base
        .op_eq::<1>(Context::initial_array_prototype(context.op_arrow() as *const Context).base.base)
        && Protectors::IsNoElementsIntact(isolate)
    {
        return true;
    }
    JSObject::PrototypeHasNoElements(
        isolate,
        internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSArray>(receiver),
    )
}

#[inline]
pub unsafe fn HasSimpleElements(current: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> bool {
    !IsCustomElementsReceiverMap(HeapObject::map(current.op_arrow() as *const HeapObject))
        && !{
            let this_1 = JSObject::GetElementsAccessor(current.op_arrow());
            ((**(this_1 as *const *const ElementsAccessor_vtable)).HasAccessors)(this_1, rt::same_bytes(current))
        }
}

#[inline]
pub unsafe fn HasOnlySimpleReceiverElements(
    isolate: *mut Isolate,
    receiver: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
) -> bool {
    // Check that we have no accessors on the receiver's elements.
    if !HasSimpleElements(receiver) {
        return false;
    }
    JSObject::PrototypeHasNoElements(isolate, receiver)
}

#[inline]
pub unsafe fn HasOnlySimpleElements(
    isolate: *mut Isolate,
    receiver: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
) -> bool {
    rt::local!(iter, PrototypeIterator);
    PrototypeIterator::ctor(iter, isolate, receiver, kStartAtReceiver, PrototypeIterator::END_AT_NULL);
    while !PrototypeIterator::IsAtEnd(iter) {
        if !IsJSObject_Tagged_HeapObject(PrototypeIterator::GetCurrent_JSPrototype(iter).base) {
            return false;
        }
        let current = PrototypeIterator::GetCurrent::<JSObject>(iter);
        if !HasSimpleElements(current) {
            return false;
        }
        PrototypeIterator::Advance(iter);
    }
    true
}

/// This method may transition the elements kind of the JSArray once, to make
/// sure that all elements provided as arguments in the specified range can be
/// added without further elements kinds transitions.
pub unsafe fn MatchArrayElementsKindToArguments(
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
    let origin_kind =
        JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    // We do not need to transition for PACKED/HOLEY_ELEMENTS.
    if IsObjectElementsKind(origin_kind) {
        return;
    }
    let mut target_kind = origin_kind;
    let last_arg_index = first_arg_index.wrapping_add(num_arguments).min(args_length);
    for i in first_arg_index..last_arg_index {
        let arg = (*args).op_index(i);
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
        JSObject::TransitionElementsKind(isolate, DirectHandle::<JSObject>::new_T_669::<JSArray>(array), target_kind);
    }
}

/// Checks if the receiver is a JSArray with fast elements that are mutable.
/// This is enough for deleting elements, but not enough for adding them (cf.
/// IsJSArrayWithAddableFastElements). Returns |false| if not applicable.
#[inline(always)]
pub unsafe fn IsJSArrayWithExtensibleFastElements(
    isolate: *mut Isolate,
    receiver: DirectHandle<Object>,
    elements_kind: *mut ElementsKind,
    array: *mut DirectHandle<JSArray>,
) -> bool {
    if !TryCast_JSArray_Object_DirectHandle(receiver, array) {
        return false;
    }
    *elements_kind =
        JSObject::GetElementsKind((*array).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    if IsFastElementsKind(*elements_kind) {
        return true;
    }
    false
}

/// Checks if the receiver is a JSArray with fast elements which can add new
/// elements. Returns |false| if not applicable.
#[inline]
pub unsafe fn IsJSArrayWithAddableFastElements(
    isolate: *mut Isolate,
    receiver: DirectHandle<Object>,
    kind: *mut ElementsKind,
    array: *mut DirectHandle<JSArray>,
) -> bool {
    if !IsJSArrayWithExtensibleFastElements(isolate, receiver, kind, array) {
        return false;
    }
    // If there may be elements accessors in the prototype chain, the fast path
    // cannot be used if there arguments to add to the array.
    if !IsJSArrayFastElementMovingAllowed(isolate, (*array).internal_op_deref_const_6bcd5()) {
        return false;
    }
    // Adding elements to the array prototype would break code that makes sure
    // it has no elements. Handle that elsewhere.
    if Isolate::IsInitialArrayPrototype(isolate, (*array).internal_op_deref_const_6bcd5()) {
        return false;
    }
    true
}

/// If |index| is Undefined, returns init_if_undefined.
/// If |index| is negative, returns length + index.
/// If |index| is positive, returns index.
/// Returned value is guaranteed to be in the interval of [0, length].
pub unsafe fn GetRelativeIndex(
    isolate: *mut Isolate,
    length: usize,
    index: DirectHandle<Object>,
    init_if_undefined: usize,
) -> Maybe<usize> {
    let mut relative_index = init_if_undefined as isize;
    if !IsUndefined(index.internal_op_deref_const_1a7e3()) {
        let mut provided_relative_index = 0.0f64;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_DirectHandle(isolate, index),
            &raw mut provided_relative_index,
        ) {
            return Maybe::<usize>::v8_new_NullMaybeType_86f7c(kNullMaybe);
        }
        if abs_f64(provided_relative_index) > length as f64 {
            return v8_Just_T_148_b0ff5::<usize>(if provided_relative_index < 0.0 { 0 } else { length });
        }
        relative_index = rt::f64_to_isize(provided_relative_index);
    }
    if relative_index < 0 {
        return v8_Just_T_148_b0ff5::<usize>((length as isize).wrapping_add(relative_index).max(0) as usize);
    }
    v8_Just_T_140_d378b::<usize>((relative_index as usize).min(length))
}

/// Returns "length", has "fast-path" for JSArrays.
pub unsafe fn GetLengthProperty(isolate: *mut Isolate, receiver: DirectHandle<JSReceiver>) -> Maybe<usize> {
    if IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        let array =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArray>(receiver, SourceLocation::CurrentIfDebug());
        let mut length: u32 = 0;
        rt::check!(
            Object::ToArrayLength(
                JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                &raw mut length
            ),
            V8_Fatal,
            c"Object::ToArrayLength(array->length(), &length)"
        );
        return v8_Just_T_148_b0ff5::<usize>(length as usize);
    }
    let mut raw_length_number = DirectHandle::<Object>::new();
    if !Object::GetLengthFromArrayLike(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut raw_length_number) {
        return Maybe::<usize>::v8_new_NullMaybeType_86f7c(kNullMaybe);
    }
    v8_Just_T_148_b0ff5::<usize>(rt::f64_to_usize(Object::NumberValue_Tagged_Object(
        raw_length_number.internal_op_deref_const_1a7e3(),
    )))
}

/// Set "length" property, has "fast-path" for JSArrays.
/// Returns Nothing if something went wrong.
pub unsafe fn SetLengthProperty(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    length: usize,
) -> MaybeDirectHandle<Object> {
    if IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        let array =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArray>(receiver, SourceLocation::CurrentIfDebug());
        if !JSArray::HasReadOnlyLength(array) {
            if JSArray::SetLength(isolate, array, length as u32).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<Object>::new_T_259::<JSReceiver>(receiver);
        }
    }
    MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as f64,
            ),
        ),
        store_origin::kMaybeKeyed,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
    ))
}

pub unsafe fn GenericArrayFill(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    value: DirectHandle<Object>,
    start: f64,
    end: f64,
) -> Tagged_Object {
    // 7. Repeat, while k < final.
    let for_with_handle_isolate = isolate;
    let mut k = start;
    let mut should_exit = !(k < end);
    let mut for_with_handle_limit = k + 1024.0;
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
                // b. Perform ? Set(O, Pk, value, true).
                if Object::SetPropertyOrElement(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    key,
                    value,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                    store_origin::kMaybeKeyed,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
                // c. Increase k by 1.
                k = k + 1.0;
            }
        }
        for_with_handle_limit += 1024.0;
    }
    // 8. Return O.
    Tagged_Object::new_TaggedImpl_1_usize(receiver.internal_op_deref_const_6bcd5().base.base)
}

/// Get a map which replaces the elements kind of an array. Unlike
/// `JSObject::GetElementsTransitionMap`, this is allowed to go backwards in the
/// ElementsKinds manifold, and may return a map which doesn't match the current
/// elements array. The caller must handle the elements array, potentially
/// reallocating if the FixedArray type doesn't match, and fill a valid value.
pub unsafe fn GetReplacedElementsKindsMap(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    origin_kind: ElementsKind,
    target_kind: ElementsKind,
) -> MaybeDirectHandle<Map> {
    let map = HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    // Fast check for JSArrays without properties.
    let native_context = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
        Map::native_context(HeapObject::map(map.op_arrow() as *const HeapObject).op_arrow()),
    );
    if Context::GetInitialJSArrayMap(native_context.op_arrow(), origin_kind).base.base.op_eq::<1>(map.base.base) {
        let maybe_target_map = Context::GetNoCell(native_context.op_arrow(), Context::ArrayMapIndex(target_kind));
        let mut target_map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        if TryCast_Map_Object_Tagged(maybe_target_map, &raw mut target_map) {
            Map::NotifyLeafMapLayoutChange(map.op_arrow(), isolate);
            return MaybeDirectHandle::<Map>::new_T_259::<Map>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                target_map, isolate,
            ));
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
    MaybeDirectHandle::<Map>::new()
}

pub unsafe fn TryFastArrayFill(
    isolate: *mut Isolate,
    args: *mut BuiltinArguments,
    receiver: DirectHandle<JSReceiver>,
    value: DirectHandle<Object>,
    start_index: usize,
    end_index: usize,
) -> bool {
    // If indices are too large, use generic path since they are stored as
    // properties, not in the element backing store.
    if end_index > kMaxUInt32 as usize {
        return false;
    }
    if !IsJSObject_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        return false;
    }
    let mut array = DirectHandle::<JSArray>::new();
    let mut kind: ElementsKind = 0;
    if !IsJSArrayWithAddableFastElements(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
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
    let origin_kind =
        JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let mut target_kind = Object::OptimalElementsKind(value.internal_op_deref_const_1a7e3());
    if target_kind != origin_kind {
        // Use a short-lived HandleScope to avoid creating several copies of the
        // elements handle which would cause issues when left-trimming later-on.
        let _scope = rt::scoped(HandleScope::new(isolate));
        let is_replacing_all_elements = start == 0
            && end as f64
                == Object::NumberValue_Tagged_Number(JSArray::length(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ));
        let mut did_transition_map = false;
        if is_replacing_all_elements {
            // For the case where we are replacing all elements, we can migrate the
            // map backwards in the elements kind chain and ignore the current
            // contents of the elements array.
            let mut new_map = DirectHandle::<Map>::new();
            if GetReplacedElementsKindsMap(isolate, array, origin_kind, target_kind)
                .internal_ToHandle_T_const_282_87837(&raw mut new_map)
            {
                let mut elements = DirectHandle::<FixedArrayBase>::internal_new_T_Isolate_ptr_439a9(
                    JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    isolate,
                );
                if IsDoubleElementsKind(origin_kind) != IsDoubleElementsKind(target_kind)
                    || FixedArrayBase::IsCowArray(elements.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                {
                    // Reallocate the elements if doubleness doesn't match or the array is
                    // copy-on-write.
                    if IsDoubleElementsKind(target_kind) {
                        elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(
                            FactoryBase::<Factory>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                end,
                                allocation_type::kYoung,
                            ),
                        );
                    } else {
                        elements = DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(
                            FactoryBase::<Factory>::internal_NewFixedArrayWithZeroes_u32_AllocationType_5042a(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                end,
                                allocation_type::kYoung,
                            ),
                        );
                    }
                }
                JSObject::SetMapAndElements(
                    isolate,
                    DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                    new_map,
                    elements,
                );
                if IsMoreGeneralElementsKindTransition(origin_kind, target_kind) {
                    // Transition through the allocation site as well if present, but
                    // only if this is a forward transition.
                    JSObject::UpdateAllocationSite::<0>(
                        isolate,
                        DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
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
                DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                target_kind,
            );
        }
    }
    let accessor =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    ((**(accessor as *const *const ElementsAccessor_vtable)).Fill)(
        accessor,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSArray>(array)),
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
    if Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        < end as f64
    {
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut ((**(accessor as *const *const ElementsAccessor_vtable)).SetLength)(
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
    /// https://tc39.es/ecma262/#sec-array.prototype.fill
    pub unsafe fn ArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.fill
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayPrototypeFill(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayPrototypeFill(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, args.receiver(), std::ptr::null::<i8>())
        .internal_To_T_const_85_50569(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    let isolate_3 = isolate;
    if !Maybe::<usize>::v8_To_T_const_78c1d(&GetLengthProperty(isolate, receiver), &raw mut length) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 3. Let relativeStart be ? ToInteger(start).
    // 4. If relativeStart < 0, let k be max((len + relativeStart), 0);
    //    else let k be min(relativeStart, len).
    let start = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut start_index: usize = 0;
    let isolate_4 = isolate;
    if !Maybe::<usize>::v8_To_T_const_78c1d(&GetRelativeIndex(isolate, length, start, 0), &raw mut start_index) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    // 5. If end is undefined, let relativeEnd be len;
    //    else let relativeEnd be ? ToInteger(end).
    // 6. If relativeEnd < 0, let final be max((len + relativeEnd), 0);
    //    else let final be min(relativeEnd, len).
    let end = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
    let mut end_index: usize = 0;
    let isolate_5 = isolate;
    if !Maybe::<usize>::v8_To_T_const_78c1d(&GetRelativeIndex(isolate, length, end, length), &raw mut end_index) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    if start_index >= end_index {
        return Tagged_Object::new_TaggedImpl_1_usize(receiver.internal_op_deref_const_6bcd5().base.base);
    }
    // Ensure indexes are within array bounds
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if TryFastArrayFill(isolate, &raw mut args, receiver, value, start_index, end_index) {
        return Tagged_Object::new_TaggedImpl_1_usize(receiver.internal_op_deref_const_6bcd5().base.base);
    }
    // We have observed `new Array(2**32-1).fill(0)` as a means to cause
    // intentional crashes. Annotate that situation for filtering.
    if length == Builtin_Impl_ArrayPrototypeFill_kSuspiciousLength
        && IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
        && start_index == 0
        && end_index == length
    {
        if Isolate::HasCrashKeyStringCallbacks(isolate) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(
                Builtin_Impl_ArrayPrototypeFill_crash_key_mutex.p(),
            )));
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
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"true".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }
    GenericArrayFill(isolate, receiver, value, start_index as f64, end_index as f64)
}

/// We have observed `new Array(2**32-1).fill(0)` as a means to cause
/// intentional crashes. Annotate that situation for filtering.
pub const Builtin_Impl_ArrayPrototypeFill_kSuspiciousLength: usize = kMaxUInt32 as usize;

pub static Builtin_Impl_ArrayPrototypeFill_crash_key_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static Builtin_Impl_ArrayPrototypeFill_crash_key: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static Builtin_Impl_ArrayPrototypeFill_crash_key_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn local_CommonArrayPush_Lambda_ref_Isolate_ptr_DirectHandle_JSReceiver_u32_Lambda__d6733(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    total_args: u32,
    element_provider: *mut GenericArrayPush_Lambda,
) -> Tagged_Object {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::GetLengthFromArrayLike(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut raw_length_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    // (Handled by caller)

    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::NumberValue_Tagged_Object(raw_length_number.internal_op_deref_const_1a7e3());
    if total_args as f64 > kMaxSafeInteger - length {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<
                    internal_Union_e13b5<Smi, HeapNumber>,
                >(
                    Isolate::factory(isolate_3),
                    message_template::kPushPastSafeLength,
                    FactoryBase::<Factory>::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        total_args as i32,
                    ),
                    raw_length_number,
                )
                .internal_op_deref_const_a21ff()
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
            let element =
                DirectHandle::<Object>::internal_new_T_674_f08ef(GenericArrayPush_Lambda::call(element_provider, i));
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::kMaxElementIndex as f64 {
                let isolate_4 = isolate;
                if Object::SetElement(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    rt::f64_to_u32(length),
                    element,
                    kThrowOnError,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    key,
                    LookupIterator::DEFAULT,
                );
                if Object::SetProperty(
                    it,
                    element,
                    store_origin::kMaybeKeyed,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                )
                .v8_IsEmpty_const_ccf13()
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
    let final_length = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, length),
    );
    let isolate_5 = isolate;
    if Object::SetProperty_Isolate_ptr(isolate, DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), final_length, store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base);
    }
    // 8. Return len.
    final_length.internal_op_deref_const_1a7e3()
}

pub unsafe fn local_CommonArrayPush_Lambda_ref_Isolate_ptr_DirectHandle_JSReceiver_u32_Lambda__2ad54(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    total_args: u32,
    element_provider: *mut GenericArrayPushVararg_Lambda,
) -> Tagged_Object {
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::GetLengthFromArrayLike(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut raw_length_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    // (Handled by caller)

    // 5. If len + arg_count > 2^53-1, throw a TypeError exception.
    let mut length = Object::NumberValue_Tagged_Object(raw_length_number.internal_op_deref_const_1a7e3());
    if total_args as f64 > kMaxSafeInteger - length {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<
                    internal_Union_e13b5<Smi, HeapNumber>,
                >(
                    Isolate::factory(isolate_3),
                    message_template::kPushPastSafeLength,
                    FactoryBase::<Factory>::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        total_args as i32,
                    ),
                    raw_length_number,
                )
                .internal_op_deref_const_a21ff()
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
            let element = GenericArrayPushVararg_Lambda::call(element_provider, i);
            // b. Perform ? Set(O, ! ToString(len), E, true).
            if length <= JSObject::kMaxElementIndex as f64 {
                let isolate_4 = isolate;
                if Object::SetElement(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    rt::f64_to_u32(length),
                    element,
                    kThrowOnError,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                    );
                }
            } else {
                let key = PropertyKey::new(isolate, length);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    key,
                    LookupIterator::DEFAULT,
                );
                if Object::SetProperty(
                    it,
                    element,
                    store_origin::kMaybeKeyed,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                )
                .v8_IsEmpty_const_ccf13()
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
    let final_length = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, length),
    );
    let isolate_5 = isolate;
    if Object::SetProperty_Isolate_ptr(isolate, DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), final_length, store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base);
    }
    // 8. Return len.
    final_length.internal_op_deref_const_1a7e3()
}

pub unsafe fn GenericArrayPush(isolate: *mut Isolate, mut args: *mut BuiltinArguments) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, (*args).receiver(), std::ptr::null::<i8>())
        .internal_To_T_const_85_50569(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 3. Let args be a List whose elements are, in left to right order,
    //    the arguments that were passed to this function invocation.
    // 4. Let arg_count be the number of elements in args.
    let arg_count = (*args).length().wrapping_sub(1);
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
    pub unsafe fn call(this: *const Self, i: u32) -> Handle<Object> {
        (**(*this).args).at::<Object>(i.wrapping_add(1) as i32)
    }
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.push
    pub unsafe fn ArrayPush(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.push
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayPush(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayPush(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    let mut array = DirectHandle::<JSArray>::new();
    let mut kind: ElementsKind = 0;
    if !IsJSArrayWithAddableFastElements(isolate, receiver, &raw mut kind, &raw mut array) {
        return GenericArrayPush(isolate, &raw mut args);
    }
    let has_read_only_length = JSArray::HasReadOnlyLength(array);
    if has_read_only_length {
        return GenericArrayPush(isolate, &raw mut args);
    }
    // Fast Elements Path
    let to_add = args.length().wrapping_sub(1);
    if to_add == 0 {
        let len: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )));
        return FactoryBase::<Factory>::NewNumberFromUint::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            len,
        )
        .internal_op_deref_const_fd519()
        .base;
    }
    // Currently fixed arrays cannot grow too big, so we should never hit this.
    // Need to ensure that the values to be pushed can be contained in the array.
    MatchArrayElementsKindToArguments(isolate, array, &raw mut args, 1, args.length().wrapping_sub(1));
    let accessor =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let mut new_length: u32 = 0;
    let isolate_2 = isolate;
    if !Maybe::<u32>::v8_To_T_const_78c1d(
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
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    FactoryBase::<Factory>::NewNumberFromUint::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, new_length)
        .internal_op_deref_const_fd519()
        .base
}

pub unsafe fn GenericArrayPushVararg(
    mut isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    mut merged_args: DirectHandle<FixedArray>,
) -> Tagged_Object {
    let total_args = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
        merged_args.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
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
    pub merged_args: *mut DirectHandle<FixedArray>,
    pub isolate: *mut *mut Isolate,
}

impl GenericArrayPushVararg_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> DirectHandle<Object> {
        let element = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                (*(*this).merged_args).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            *(*this).isolate,
        );
        if IsTheHole(element.internal_op_deref_const_1a7e3()) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        element
    }
}

pub unsafe fn GenericArrayPop(isolate: *mut Isolate, args: *mut BuiltinArguments) -> Tagged_Object {
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, (*args).receiver(), std::ptr::null::<i8>())
        .internal_To_T_const_85_50569(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut raw_length_number = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !Object::GetLengthFromArrayLike(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut raw_length_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let length = Object::NumberValue_Tagged_Object(raw_length_number.internal_op_deref_const_1a7e3());
    // 3. If len is zero, then.
    if length == 0.0 {
        // a. Perform ? Set(O, "length", 0, true).
        let isolate_4 = isolate;
        if Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::zero(), isolate)),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        // b. Return undefined.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // 4. Else len > 0.
    // a. Let new_len be len-1.
    let new_length = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
        FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, length - 1.0),
    );
    // b. Let index be ! ToString(newLen).
    rt::local!(index, PropertyKey);
    PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(index, isolate, new_length);
    // c. Let element be ? Get(O, index).
    let mut element = DirectHandle::<Object>::new();
    let isolate_5 = isolate;
    if !Object::GetPropertyOrElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver), *index)
        .internal_To_T_const_85_50569(&raw mut element)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    // d. Perform ? DeletePropertyOrThrow(O, index).
    if JSReceiver::DeletePropertyOrElement(isolate, receiver, *index, language_mode::kStrict).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // e. Perform ? Set(O, "length", newLen, true).
    let isolate_6 = isolate;
    if Object::SetProperty_Isolate_ptr(isolate, DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), new_length, store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError)).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base);
    }
    // f. Return element.
    element.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.pop
    pub unsafe fn ArrayPop(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.pop
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayPop(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayPop(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver());
    let mut array = DirectHandle::<JSArray>::new();
    let mut kind: ElementsKind = 0;
    if !IsJSArrayWithExtensibleFastElements(isolate, receiver, &raw mut kind, &raw mut array) {
        return GenericArrayPop(isolate, &raw mut args);
    }
    let len: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )));
    if JSArray::HasReadOnlyLength(array) {
        return GenericArrayPop(isolate, &raw mut args);
    }
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut result = DirectHandle::<Object>::new();
    if IsJSArrayFastElementMovingAllowed(isolate, array.internal_op_deref_const_6bcd5()) {
        let this_1 = ElementsAccessor::ForKind(kind);
        return ((**(this_1 as *const *const ElementsAccessor_vtable)).Pop)(this_1, isolate, rt::same_bytes(array));
    }
    // Use Slow Lookup otherwise
    let new_length = len.wrapping_sub(1);
    let isolate_2 = isolate;
    if !JSReceiver::GetElement(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array), new_length)
        .internal_To_T_const_85_50569(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // The length could have become read-only during the last GetElement() call,
    // so check again.
    if JSArray::HasReadOnlyLength(array) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_32ef(
                    Isolate::factory(isolate_3),
                    message_template::kStrictReadOnlyProperty,
                    FactoryBase::<Factory>::internal_length_string_e82f3(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    Object::TypeOf(isolate, DirectHandle::<Object>::new_T_669::<JSArray>(array)),
                    array,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut set_len_ok = false;
    let isolate_4 = isolate;
    if !Maybe::<bool>::v8_To_T_const_78c1d(&JSArray::SetLength(isolate, array, new_length), &raw mut set_len_ok) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// Returns true, iff we can use ElementsAccessor for fast array modifications.
pub unsafe fn CanUseFastArrayModification(
    isolate: *mut Isolate,
    receiver: DirectHandle<Object>,
    kind: *mut ElementsKind,
) -> bool {
    if Isolate::force_slow_path(isolate) {
        return false;
    }
    let mut array = DirectHandle::<JSArray>::new();
    IsJSArrayWithExtensibleFastElements(isolate, receiver, kind, &raw mut array)
        && IsJSArrayFastElementMovingAllowed(isolate, array.internal_op_deref_const_6bcd5())
        && !JSArray::HasReadOnlyLength(array)
}

pub unsafe fn GenericArrayShift(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    length: f64,
) -> Tagged_Object {
    // 4. Let first be ? Get(O, "0").
    let mut first = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver), 0)
        .internal_To_T_const_85_50569(&raw mut first)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 5. Let k be 1.
    // 6. Repeat, while k < len.
    let for_with_handle_isolate = isolate;
    let mut k: f64 = 1.0;
    let mut should_exit = !(k < length);
    let mut for_with_handle_limit = k + 1024.0;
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
                let isolate_3 = isolate;
                if !Maybe::<bool>::v8_To_T_const_78c1d(
                    &JSReceiver::HasPropertyOrElement(isolate, receiver, from),
                    &raw mut from_present,
                ) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
                    );
                }
                // d. If fromPresent is true, then.
                if from_present {
                    // i. Let fromVal be ? Get(O, from).
                    let mut from_val = DirectHandle::<Object>::new();
                    let isolate_4 = isolate;
                    if !Object::GetPropertyOrElement(
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                        from,
                    )
                    .internal_To_T_const_85_50569(&raw mut from_val)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                        );
                    }
                    // ii. Perform ? Set(O, to, fromVal, true).
                    let isolate_5 = isolate;
                    if Object::SetPropertyOrElement(
                        isolate,
                        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                        to,
                        from_val,
                        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                        store_origin::kMaybeKeyed,
                    )
                    .IsEmpty()
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                        );
                    }
                } else {
                    // e. Else fromPresent is false,
                    // i. Perform ? DeletePropertyOrThrow(O, to).
                    if JSReceiver::DeletePropertyOrElement(isolate, receiver, to, language_mode::kStrict)
                        .v8_IsEmpty_const_ccf13()
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                        );
                    }
                }
                // f. Increase k by 1.
                k = k + 1.0;
            }
        }
        for_with_handle_limit += 1024.0;
    }
    // 7. Perform ? DeletePropertyOrThrow(O, ! ToString(len-1)).
    let new_length_key = PropertyKey::new(isolate, length - 1.0);
    if JSReceiver::DeletePropertyOrElement(isolate, receiver, new_length_key, language_mode::kStrict)
        .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // 8. Perform ? Set(O, "length", len-1, true).
    let isolate_6 = isolate;
    if SetLengthProperty(isolate, receiver, rt::f64_to_usize(length - 1.0)).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    // 9. Return first.
    first.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-array.prototype.shift
    pub unsafe fn ArrayShift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.shift
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayShift(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayShift(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut kind: ElementsKind = 0;
    if CanUseFastArrayModification(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        &raw mut kind,
    ) {
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSAny,
            JSArray,
        >(
            args.receiver(),
            SourceLocation::CurrentIfDebug(),
        ));
        let this_1 = ElementsAccessor::ForKind(kind);
        return ((**(this_1 as *const *const ElementsAccessor_vtable)).Shift)(this_1, isolate, rt::same_bytes(array));
    }
    // 1. Let O be ? ToObject(this value).
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, args.receiver(), std::ptr::null::<i8>())
        .internal_To_T_const_85_50569(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 2. Let len be ? ToLength(? Get(O, "length")).
    let mut length: usize = 0;
    let isolate_3 = isolate;
    if !Maybe::<usize>::v8_To_T_const_78c1d(&GetLengthProperty(isolate, receiver), &raw mut length) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 3. If len is zero, then.
    if length == 0 {
        // a. Perform ? Set(O, "length", 0, true).
        let isolate_4 = isolate;
        if SetLengthProperty(isolate, receiver, length).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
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
    /// https://tc39.es/ecma262/#sec-array.prototype.unshift
    pub unsafe fn ArrayUnshift(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-array.prototype.unshift
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayUnshift(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayUnshift(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array =
        DirectHandle::<JSArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSArray>(
            args.receiver(),
            SourceLocation::CurrentIfDebug(),
        ));
    // These are checked in the Torque builtin.
    MatchArrayElementsKindToArguments(isolate, array, &raw mut args, 1, args.length().wrapping_sub(1));
    let to_add = args.length().wrapping_sub(1);
    if to_add == 0 {
        return JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base;
    }
    // Currently fixed arrays cannot grow too big, so we should never hit this.
    let accessor =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let mut new_length: u32 = 0;
    let isolate_2 = isolate;
    if !Maybe::<u32>::v8_To_T_const_78c1d(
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
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(new_length as i32).base)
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
    pub isolate_: *mut Isolate,
    /// Always a global handle.
    pub storage_: Handle<Union_JSReceiver_2d8f>,
    /// Index after last seen index. Always less than or equal to
    /// JSArray::kMaxArrayLength.
    pub index_offset_: u32,
    pub bit_field_: u32,
}

impl rt::Destroy for ArrayConcatVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConcatVisitor) { ArrayConcatVisitor::dtor(this) }
}

impl ArrayConcatVisitor {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        storage: DirectHandle<Union_JSReceiver_2d8f>,
        fast_elements: bool,
    ) -> Self {
        Self {
            isolate_: isolate,
            storage_: GlobalHandles::internal_Create_T_19_f8bbd::<Union_JSReceiver_2d8f>(
                Isolate::global_handles(isolate),
                storage.internal_op_deref_const_5a375(),
            ),
            index_offset_: 0,
            bit_field_: BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(fast_elements)
                | BitField_bool_1_1::base_encode_bool_2f93b::<{ base_kShift_41d33 }>(false)
                | BitField_bool_2_1::base_encode_bool_2f93b::<{ base_kShift_e82a8 }>(IsFixedArray_Tagged_HeapObject(
                    storage.internal_op_deref_const_5a375().base,
                ))
                | BitField_bool_3_1::base_encode_bool_2f93b::<{ base_kShift_26d4c }>(
                    IsFixedArray_Tagged_HeapObject(storage.internal_op_deref_const_5a375().base)
                        || (!IsCustomElementsReceiverMap(HeapObject::map(
                            storage.op_arrow().internal_op_arrow_const_98e75().base.op_arrow(),
                        )) && !IsJSTypedArray_Tagged_HeapObject(storage.internal_op_deref_const_5a375().base)),
                ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::clear_storage(this); }

    #[inline]
    pub unsafe fn visit(this: *mut Self, i: u32, elm: DirectHandle<Object>) -> bool {
        let index = (*this).index_offset_.wrapping_add(i);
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
                direct_handle::<JSReceiver>(internal_Cast_T_SourceLocation_520_d4b93::<
                    Union_JSReceiver_2d8f,
                    JSReceiver,
                >((*this).storage_, SourceLocation::CurrentIfDebug())),
                PropertyKey::new((*this).isolate_, index as f64),
                elm,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            )
            .v8_IsEmpty_const_ccf13()
            {
                return false;
            }
            return true;
        }
        if Self::fast_elements(this) {
            if index
                < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    Self::storage_fixed_array(this).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const FixedArrayBase,
                ))
            {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    Self::storage_fixed_array(this).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    index,
                    elm.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
                return true;
            }
            // Our initial estimate of length was foiled, possibly by
            // getters on the arrays increasing the length of later arrays
            // during iteration.
            // This shouldn't happen in anything but pathological cases.
            Self::SetDictionaryMode(this);
            // Fall-through to dictionary mode.
        }
        let dict = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<Union_JSReceiver_2d8f, NumberDictionary>(
                (*this).storage_.internal_op_deref_const_693fd(),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        // The object holding this backing store has just been allocated, so
        // it cannot yet be used as a prototype.
        let not_a_prototype_holder = DirectHandle::<JSObject>::new();
        let result = NumberDictionary::Set_DirectHandle(
            (*this).isolate_,
            dict,
            index,
            elm,
            not_a_prototype_holder,
            PropertyDetails::Empty(property_cell_type::kNoCell),
        );
        if !result.is_identical_to_711::<NumberDictionary>(dict) {
            // Dictionary needed to grow.
            Self::clear_storage(this);
            Self::set_storage(
                this,
                internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                    result.internal_op_deref_const_6bcd5(),
                ),
            );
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
                > *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    internal_Cast_T_SourceLocation_520_31341::<Union_JSReceiver_2d8f, FixedArrayBase>(
                        (*this).storage_.internal_op_deref_const_693fd(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ))
        {
            Self::SetDictionaryMode(this);
        }
    }

    #[inline]
    pub unsafe fn exceeds_array_limit(this: *const Self) -> bool {
        BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn ToArray(this: *mut Self) -> DirectHandle<JSArray> {
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
            Isolate::factory((*this).isolate_),
            0,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        let length = DirectHandle_Number::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            (*this).index_offset_ as f64,
        ));
        let map = JSObject::GetElementsTransitionMap(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            if Self::fast_elements(this) { HOLEY_ELEMENTS } else { DICTIONARY_ELEMENTS },
        );
        let raw = array.internal_op_deref_const_6bcd5();
        JSArray::set_length_Tagged_Number(raw.op_arrow(), length.internal_op_deref_const_8c205(), UPDATE_WRITE_BARRIER);
        JSObject::set_elements(
            raw.op_arrow() as *mut JSObject,
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                Self::storage_fixed_array(this).internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            raw.op_arrow() as *mut HeapObject,
            (*this).isolate_,
            map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
        array
    }

    #[inline]
    pub unsafe fn ToJSReceiver(this: *mut Self) -> MaybeDirectHandle<JSReceiver> {
        let result = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Union_JSReceiver_2d8f,
            JSReceiver,
        >(
            (*this).storage_,
            SourceLocation::CurrentIfDebug(),
        ));
        let length =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                (*this).index_offset_ as f64,
            ));
        if Object::SetProperty_Isolate_ptr(
            (*this).isolate_,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(result),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            length,
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(result)
    }

    #[inline]
    pub unsafe fn has_simple_elements(this: *const Self) -> bool {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>((*this).bit_field_)
    }

    /// Convert storage to dictionary mode.
    #[inline]
    pub unsafe fn SetDictionaryMode(this: *mut Self) {
        let current_storage = Self::storage_fixed_array(this);
        let current_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            current_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let mut slow_storage = DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1((*this).isolate_, current_length, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
        let for_with_handle_isolate = (*this).isolate_;
        let mut i: u32 = 0;
        let mut should_exit = i >= current_length;
        let mut for_with_handle_limit = i.wrapping_add(1024);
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
                    let element = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            current_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        (*this).isolate_,
                    );
                    if !IsTheHole(element.internal_op_deref_const_1a7e3()) {
                        // The object holding this backing store has just been allocated, so
                        // it cannot yet be used as a prototype.
                        let not_a_prototype_holder = DirectHandle::<JSObject>::new();
                        let new_storage = NumberDictionary::Set_DirectHandle(
                            (*this).isolate_,
                            slow_storage,
                            i,
                            element,
                            not_a_prototype_holder,
                            PropertyDetails::Empty(property_cell_type::kNoCell),
                        );
                        if !new_storage.is_identical_to_711::<NumberDictionary>(slow_storage) {
                            slow_storage = HandleScope::internal_CloseAndEscape_T_254_693d5::<NumberDictionary>(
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
        Self::set_storage(
            this,
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                slow_storage.internal_op_deref_const_6bcd5(),
            ),
        );
        Self::set_fast_elements(this, false);
    }

    #[inline]
    pub unsafe fn clear_storage(this: *mut Self) { GlobalHandles::Destroy((*this).storage_.base.location()); }

    #[inline]
    pub unsafe fn set_storage(this: *mut Self, storage: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        (*this).storage_ =
            Handle::<Union_JSReceiver_2d8f>::new_T_172::<FixedArray>(GlobalHandles::internal_Create_T_19_50ebd::<
                FixedArray,
            >(
                Isolate::global_handles((*this).isolate_),
                storage,
            ));
    }

    #[inline]
    pub unsafe fn fast_elements(this: *const Self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn set_fast_elements(this: *mut Self, fast: bool) {
        (*this).bit_field_ = BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >((*this).bit_field_, fast);
    }

    #[inline]
    pub unsafe fn set_exceeds_array_limit(this: *mut Self, exceeds: bool) {
        (*this).bit_field_ = BitField_bool_1_1::update_u32_bool::<
            { BitField_bool_1_1::base_kMask_abb4b },
            { base_kShift_41d33 },
        >((*this).bit_field_, exceeds);
    }

    #[inline]
    pub unsafe fn is_fixed_array(this: *const Self) -> bool {
        BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn storage_fixed_array(this: *mut Self) -> DirectHandle<FixedArray> {
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Union_JSReceiver_2d8f,
            FixedArray,
        >(
            (*this).storage_, SourceLocation::CurrentIfDebug()
        ))
    }
}

pub unsafe fn EstimateElementCount(isolate: *mut Isolate, array: DirectHandle<JSArray>) -> u32 {
    let length: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )));
    let mut element_count: i32 = 0;
    match JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject) {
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
            let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..fast_length {
                if !IsTheHole(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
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
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject).base,
            ) {
                break 'switch;
            }
            let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..fast_length {
                if !FixedDoubleArray::is_the_hole(elements.op_arrow(), i as u32) {
                    element_count = element_count.wrapping_add(1);
                }
            }
        }
        DICTIONARY_ELEMENTS => {
            let dictionary = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            );
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut range_1 = HashTableBase::IterateEntries(dictionary.op_arrow() as *const HashTableBase);
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key = HashTable::<NumberDictionary, NumberDictionaryShape>::KeyAt::<
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                >(
                    dictionary.op_arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>, i
                );
                if HashTable::<NumberDictionary, NumberDictionaryShape>::IsKey(roots, key) {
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
    object: DirectHandle<JSObject>,
    range: u32,
    indices: *mut vector_BigO,
) {
    let kind = JSObject::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
            let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                elements.op_arrow() as *const FixedArrayBase,
            ));
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !IsTheHole(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                )) {
                    vector_BigO::__Cr_push_back_T_7444b(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        HOLEY_DOUBLE_ELEMENTS | PACKED_DOUBLE_ELEMENTS => 'switch: {
            if IsFixedArray_Tagged_HeapObject(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            ) {
                break 'switch;
            }
            let elements = DirectHandle::<FixedDoubleArray>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
            if range < length {
                length = range;
            }
            let mut i: u32 = 0;
            while i < length {
                if !FixedDoubleArray::is_the_hole(elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i) {
                    vector_BigO::__Cr_push_back_T_7444b(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        DICTIONARY_ELEMENTS => {
            let dict = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let capacity = HashTableBase::Capacity(dict.op_arrow() as *const HashTableBase);
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let for_with_handle_isolate = isolate;
            let mut j: u32 = 0;
            let mut should_exit = j >= capacity;
            let mut for_with_handle_limit = j.wrapping_add(1024);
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
                            let k = HashTable::<NumberDictionary, NumberDictionaryShape>::KeyAt::<
                                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                                {
                                    HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7
                                },
                            >(
                                dict.op_arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                                InternalIndex::new(j as usize),
                            );
                            if !HashTable::<NumberDictionary, NumberDictionaryShape>::IsKey(roots, k) {
                                break 'next;
                            }
                            let index: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Object(k));
                            if index < range {
                                vector_BigO::__Cr_push_back_T_7444b(indices, index);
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
                internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSTypedArray>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            );
            if range as usize <= length {
                length = range as usize;
                // We will add all indices, so we might as well clear it first
                // and avoid duplicates.
                vector_BigO::__Cr_clear_b473f(indices);
            }
            // {range} puts a cap on {length}.
            let mut i: u32 = 0;
            while (i as usize) < length {
                vector_BigO::__Cr_push_back_T_7444b(indices, i);
                i = i.wrapping_add(1);
            }
            if length == range as usize {
                // All indices accounted for already.
                return;
            }
        }
        FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            let elements = JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let raw_object = object.internal_op_deref_const_6bcd5();
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
                    vector_BigO::__Cr_push_back_T_7444b(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        FAST_STRING_WRAPPER_ELEMENTS | SLOW_STRING_WRAPPER_ELEMENTS => {
            let js_value = internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSPrimitiveWrapper>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let string = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(
                    JSPrimitiveWrapper::value(js_value.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let mut i: u32 = 0;
            let limit = length.min(range);
            while i < limit {
                vector_BigO::__Cr_push_back_T_7444b(indices, i);
                i = i.wrapping_add(1);
            }
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            while i < range {
                if ElementsAccessor::HasElement(
                    accessor,
                    isolate,
                    object.internal_op_deref_const_6bcd5(),
                    i,
                    ALL_PROPERTIES,
                ) {
                    vector_BigO::__Cr_push_back_T_7444b(indices, i);
                }
                i = i.wrapping_add(1);
            }
        }
        WASM_ARRAY_ELEMENTS => {
            // TODO(ishell): implement
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        NO_ELEMENTS => {}
        _ => {}
    }
    rt::local!(iter, PrototypeIterator);
    PrototypeIterator::ctor_DirectHandle_JSReceiver(
        iter,
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(object),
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
            PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSObject>(iter),
            range,
            indices,
        );
    }
}

pub unsafe fn IterateElementsSlow(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    length: u32,
    visitor: *mut ArrayConcatVisitor,
) -> bool {
    let for_with_handle_isolate = isolate;
    let mut i: u32 = 0;
    let mut should_exit = i >= length;
    let mut for_with_handle_limit = i.wrapping_add(1024);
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
                if maybe.v8_IsNothing_const_179c1() {
                    return false;
                }
                if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe) {
                    let mut element_value = DirectHandle::<Object>::new();
                    if !JSReceiver::GetElement(isolate, receiver, i)
                        .internal_To_T_const_85_50569(&raw mut element_value)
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

/// *
/// A helper function that visits "array" elements of a JSReceiver in numerical
/// order.
///
/// The visitor argument called for each existing element in the array
/// with the element index and the element's value.
/// Afterwards it increments the base-index of the visitor by the array
/// length.
/// Returns false if any access threw an exception, otherwise true.
pub unsafe fn IterateElements(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    visitor: *mut ArrayConcatVisitor,
) -> bool {
    let mut length: u32 = 0;
    if IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        let array =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArray>(receiver, SourceLocation::CurrentIfDebug());
        length = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )));
    } else {
        let mut val = DirectHandle::<Object>::new();
        if !Object::GetLengthFromArrayLike(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut val) {
            return false;
        }
        if ArrayConcatVisitor::index_offset(visitor) as f64
            + Object::NumberValue_Tagged_Object(val.internal_op_deref_const_1a7e3())
            > kMaxSafeInteger
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kInvalidArrayLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // TODO(caitp): Support larger element indexes (up to 2^53-1).
        if !Object::ToUint32(val.internal_op_deref_const_1a7e3(), &raw mut length) {
            length = 0;
        }
        // TODO(cbruni): handle other element kind as well
        return IterateElementsSlow(isolate, receiver, length, visitor);
    }
    if !ArrayConcatVisitor::has_simple_elements(visitor)
        || !HasOnlySimpleElements(isolate, receiver.internal_op_deref_const_6bcd5())
    {
        return IterateElementsSlow(isolate, receiver, length, visitor);
    }
    let array =
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArray>(receiver, SourceLocation::CurrentIfDebug());
    match JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject) {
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
            let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let for_with_handle_isolate = isolate;
            let mut j: u32 = 0;
            let mut should_exit = j >= length;
            let mut for_with_handle_limit = j.wrapping_add(1024);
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
                        let mut element_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                j,
                            ),
                            isolate,
                        );
                        if !IsTheHole(element_value.internal_op_deref_const_1a7e3()) {
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        } else {
                            let maybe = JSReceiver::HasElement(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                                j,
                            );
                            if maybe.v8_IsNothing_const_179c1() {
                                return false;
                            }
                            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe) {
                                // Call GetElement on array, not its prototype, or getters won't
                                // have the correct receiver.
                                if !JSReceiver::GetElement(
                                    isolate,
                                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                                    j,
                                )
                                .internal_To_T_const_85_50569(&raw mut element_value)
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
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject).base,
            ) {
                break 'switch;
            }
            let elements = DirectHandle::<FixedDoubleArray>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let for_with_handle_isolate = isolate;
            let mut j: u32 = 0;
            let mut should_exit = j >= length;
            let mut for_with_handle_limit = j.wrapping_add(1024);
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
                        if FixedDoubleArray::is_the_hole(
                            elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            j,
                        ) {
                            let maybe = JSReceiver::HasElement(
                                isolate,
                                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                                j,
                            );
                            if maybe.v8_IsNothing_const_179c1() {
                                return false;
                            }
                            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe) {
                                // Call GetElement on array, not its prototype, or getters won't
                                // have the correct receiver.
                                let mut element_value = DirectHandle::<Object>::new();
                                if !JSReceiver::GetElement(
                                    isolate,
                                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                                    j,
                                )
                                .internal_To_T_const_85_50569(&raw mut element_value)
                                {
                                    return false;
                                }
                                if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                    return false;
                                }
                            }
                        } else if FixedDoubleArray::is_undefined(
                            elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            j,
                        ) {
                            let mut element_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                                FactoryBase::<Factory>::internal_undefined_value_cd139(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            );
                            if !ArrayConcatVisitor::visit(visitor, j, element_value) {
                                return false;
                            }
                        } else {
                            let double_value = FixedDoubleArray::get_scalar(
                                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                j,
                            );
                            let mut element_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<
                                internal_Union_e13b5<Smi, HeapNumber>,
                            >(
                                FactoryBase::<Factory>::NewNumber::<0>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                double_value,
                            )
                            );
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
            let dict = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSObject::element_dictionary(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                ),
                isolate,
            );
            let mut indices = vector_BigO::new();
            let _indices = rt::guard(&raw mut indices);
            vector_BigO::__Cr_reserve_usize_4df19(
                &raw mut indices,
                (HashTableBase::Capacity(
                    dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
                ) / 2) as usize,
            );
            // Collect all indices in the object and the prototypes less
            // than length. This might introduce duplicates in the indices list.
            CollectElementIndices(
                isolate,
                DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                length,
                &raw mut indices,
            );
            sort___wrap_iter_u32_ptr(vector_BigO::begin(&raw mut indices), vector_BigO::end(&raw mut indices));
            let n = vector_BigO::size(&raw const indices);
            let for_with_handle_isolate = isolate;
            let mut j: usize = 0;
            let mut should_exit = j >= n;
            let mut for_with_handle_limit = j.wrapping_add(1024);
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
                        let mut index = *vector_BigO::op_index(&raw mut indices, j);
                        let mut element = DirectHandle::<Object>::new();
                        if !JSReceiver::GetElement(
                            isolate,
                            DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                            index,
                        )
                        .internal_To_T_const_85_50569(&raw mut element)
                        {
                            return false;
                        }
                        if !ArrayConcatVisitor::visit(visitor, index, element) {
                            return false;
                        }
                        // Skip to next different index (i.e., omit duplicates).
                        loop {
                            j = j.wrapping_add(1);
                            if !(j < n && *vector_BigO::op_index(&raw mut indices, j) == index) {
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
            let mut should_exit = index >= length;
            let mut for_with_handle_limit = index.wrapping_add(1024);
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
                        let mut element = DirectHandle::<Object>::new();
                        if !JSReceiver::GetElement(
                            isolate,
                            DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                            index,
                        )
                        .internal_To_T_const_85_50569(&raw mut element)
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
            // TODO(ishell): implement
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

pub unsafe fn IsConcatSpreadable(isolate: *mut Isolate, obj: DirectHandle<Object>) -> Maybe<bool> {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle::<JSReceiver>::new();
    if !TryCast_JSReceiver_Object_DirectHandle(obj, &raw mut receiver) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    if !Protectors::IsIsConcatSpreadableLookupChainIntact(isolate)
        || JSReceiver::HasProxyInPrototype(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
    {
        // Slow path if @@isConcatSpreadable has been used.
        let key = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_is_concat_spreadable_symbol_0148b(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let mut value = DirectHandle::<Object>::new();
        let maybeValue = Runtime::GetObjectProperty(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
            DirectHandle::<Object>::new_T_669::<Symbol>(key),
            DirectHandle::<JSAny>::new(),
            std::ptr::null_mut::<bool>(),
        );
        if !maybeValue.internal_ToHandle_T_const_282_87837(&raw mut value) {
            return v8_Nothing_135_9b137();
        }
        if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
            return v8_Just_T_148_b0ff5::<bool>(Object::BooleanValue::<Isolate>(
                value.internal_op_deref_const_1a7e3(),
                isolate,
            ));
        }
    }
    Object::IsArray(DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver))
}

pub unsafe fn Slow_ArrayConcat(
    args: *mut BuiltinArguments,
    species: DirectHandle<Object>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let argument_count = (*args).length();
    let is_array_species = species
        .internal_op_deref_const_1a7e3()
        .base
        .op_eq::<1>(Context::array_function(Isolate::context(isolate).op_arrow()).base.base);
    // Pass 1: estimate the length and number of elements of the result.
    // The actual length can be larger if any of the arguments have getters
    // that mutate other arguments (but will otherwise be precise).
    // The number of elements is precise if there are no inherited elements.

    let mut kind = PACKED_SMI_ELEMENTS;
    let mut estimate_result_length: u32 = 0;
    let mut estimate_nof: u32 = 0;
    let for_with_handle_isolate = isolate;
    let mut i: i32 = 0;
    let mut should_exit = i >= argument_count;
    let mut for_with_handle_limit = i.wrapping_add(1024);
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
                let obj = DirectHandle::<Object>::internal_new_T_674_f08ef((*args).at::<Object>(i));
                let length_estimate: u32;
                let element_estimate: u32;
                if IsJSArray(obj.internal_op_deref_const_1a7e3()) {
                    let array = internal_Cast_T_SourceLocation_520_cef79::<Object, JSArray>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    );
                    length_estimate = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )));
                    if length_estimate != 0 {
                        let mut array_kind = GetPackedElementsKind(JSObject::GetElementsKind(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject,
                        ));
                        if IsAnyNonextensibleElementsKind(array_kind) {
                            array_kind = PACKED_ELEMENTS;
                        }
                        kind = GetMoreGeneralElementsKind(kind, array_kind);
                    }
                    element_estimate = EstimateElementCount(isolate, array);
                } else {
                    if IsHeapObject(obj.internal_op_deref_const_1a7e3()) {
                        kind = GetMoreGeneralElementsKind(
                            kind,
                            if IsNumber(obj.internal_op_deref_const_1a7e3()) {
                                PACKED_DOUBLE_ELEMENTS
                            } else {
                                PACKED_ELEMENTS
                            },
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
    let fast_case = is_array_species
        && estimate_nof.wrapping_mul(2) >= estimate_result_length
        && Protectors::IsIsConcatSpreadableLookupChainIntact(isolate);
    if fast_case && kind == PACKED_DOUBLE_ELEMENTS {
        let mut storage = DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                estimate_result_length,
                allocation_type::kYoung,
            ),
        );
        let mut j: u32 = 0;
        let mut failure = false;
        if estimate_result_length > 0 {
            let double_storage = internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                storage,
                SourceLocation::CurrentIfDebug(),
            );
            for i in 0..argument_count {
                let obj = DirectHandle::<Object>::internal_new_T_674_f08ef((*args).at::<Object>(i));
                if IsSmi_Tagged_Object(obj.internal_op_deref_const_1a7e3()) {
                    FixedDoubleArray::set(
                        double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        j,
                        Smi::ToInt(obj.internal_op_deref_const_1a7e3()) as f64,
                    );
                    j = j.wrapping_add(1);
                } else if IsNumber(obj.internal_op_deref_const_1a7e3()) {
                    FixedDoubleArray::set(
                        double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        j,
                        Object::NumberValue_Tagged_Object(obj.internal_op_deref_const_1a7e3()),
                    );
                    j = j.wrapping_add(1);
                } else {
                    let array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                        obj.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let has_array_prototype = JSArray::HasArrayPrototype(array.op_arrow(), isolate);
                    let length: u32 =
                        rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow())));
                    match JSObject::GetElementsKind(array.op_arrow() as *const JSObject) {
                        HOLEY_DOUBLE_ELEMENTS | PACKED_DOUBLE_ELEMENTS => 'switch: {
                            // Empty array is FixedArray but not FixedDoubleArray.
                            if length == 0 {
                                break 'switch;
                            }
                            let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                                JSObject::elements(array.op_arrow() as *const JSObject),
                                SourceLocation::CurrentIfDebug(),
                            );
                            for k in 0..length {
                                let is_hole = FixedDoubleArray::is_the_hole(elements.op_arrow(), k);
                                // V8_ENABLE_UNDEFINED_DOUBLE
                                if is_hole || FixedDoubleArray::is_undefined(elements.op_arrow(), k) {
                                    if has_array_prototype && Protectors::IsNoElementsIntact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = HOLEY_DOUBLE_ELEMENTS;
                                        if is_hole {
                                            FixedDoubleArray::set_the_hole(
                                                double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                                j,
                                            );
                                        } else {
                                            FixedDoubleArray::set_undefined(
                                                double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                                        double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                            let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                                JSObject::elements(array.op_arrow() as *const JSObject),
                                SourceLocation::CurrentIfDebug(),
                            );
                            for k in 0..length {
                                let element = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                    k,
                                );
                                if element.base.op_eq::<1>(the_hole.base) {
                                    if has_array_prototype && Protectors::IsNoElementsIntact(isolate) {
                                        // If we do not have elements on the prototype chain,
                                        // we can generate a HOLEY_DOUBLE_ELEMENTS.
                                        kind = HOLEY_DOUBLE_ELEMENTS;
                                        FixedDoubleArray::set_the_hole(
                                            double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            j,
                                        );
                                    } else {
                                        failure = true;
                                        break;
                                    }
                                } else {
                                    let int_value = Smi::ToInt(element);
                                    FixedDoubleArray::set(
                                        double_storage.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                .internal_op_deref_const_a21ff()
                .base
                .base,
            );
        }
        // In case of failure, fall through.
    }
    let mut storage = DirectHandle::<Union_JSReceiver_2d8f>::new();
    if fast_case {
        if estimate_result_length > FixedArray::kMaxLength {
            // TODO(ishell): eventually, this should be thrown by NewFixedArrayXXX.
            let isolate_2 = isolate;
            return Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kInvalidArrayLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // The backing storage array must have non-existing elements to preserve
        // holes across concat operations.
        storage = DirectHandle::<Union_JSReceiver_2d8f>::internal_new_T_674_84c5b::<FixedArray>(
            FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                estimate_result_length,
                allocation_type::kYoung,
            ),
        );
    } else if is_array_species {
        if !HashTable::<NumberDictionary, NumberDictionaryShape>::internal_TryNew_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__eb3d5(isolate, estimate_nof, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY).internal_To_T_const_85_94851::<Union_JSReceiver_2d8f>(&raw mut storage) {
            // We hit the capacity limit.
            let isolate_3 = isolate;
            return Isolate::Throw(isolate_3, Tagged_Object::new_TaggedImpl_1_usize(Factory::NewRangeError(Isolate::factory(isolate_3), message_template::kInvalidArrayLength).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
        }
    } else {
        let length = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            isolate,
        );
        let mut storage_object = DirectHandle::<JSReceiver>::new();
        let isolate_4 = isolate;
        if !Execution::New_DirectHandle_Object(
            isolate,
            species,
            species,
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw const length, 1),
            side_effect_type::kHasSideEffect,
        )
        .internal_To_T_const_289_0bbc7(&raw mut storage_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        storage = DirectHandle::<Union_JSReceiver_2d8f>::new_T_669::<JSReceiver>(storage_object);
    }
    let mut visitor = ArrayConcatVisitor::new(isolate, storage, fast_case);
    let _visitor = rt::guard(&raw mut visitor);
    for i in 0..argument_count {
        let obj = DirectHandle::<Object>::internal_new_T_674_f08ef((*args).at::<Object>(i));
        let spreadable = IsConcatSpreadable(isolate, obj);
        if spreadable.v8_IsEmpty_const_ccf13() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const spreadable) {
            let object =
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(obj, SourceLocation::CurrentIfDebug());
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
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_5), message_template::kInvalidArrayLength)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_array_species {
        Tagged_Object::new_TaggedImpl_1_usize(
            ArrayConcatVisitor::ToArray(&raw mut visitor).internal_op_deref_const_6bcd5().base.base,
        )
    } else {
        let mut result = DirectHandle::<JSReceiver>::new();
        let isolate_6 = isolate;
        if !ArrayConcatVisitor::ToJSReceiver(&raw mut visitor).internal_To_T_const_289_0bbc7(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
    }
}

pub unsafe fn IsSimpleArray(isolate: *mut Isolate, obj: DirectHandle<JSArray>) -> bool {
    let map = HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    // If there is only the 'length' property we are fine.
    if Map::prototype(map.op_arrow()).base.base.op_eq::<1>(
        Context::initial_array_prototype(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
        )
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

pub unsafe fn Fast_ArrayConcat(isolate: *mut Isolate, args: *mut BuiltinArguments) -> MaybeDirectHandle<JSArray> {
    if !Protectors::IsIsConcatSpreadableLookupChainIntact(isolate) {
        return MaybeDirectHandle::<JSArray>::new();
    }
    // We shouldn't overflow when adding another len.
    let n_arguments = (*args).length();
    let mut result_len: u32 = 0;
    // Iterate through all the arguments performing checks
    // and calculating total length.
    for i in 0..n_arguments {
        let arg = (*args).op_index(i);
        if !IsJSArray(arg) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        if !HasOnlySimpleReceiverElements(
            isolate,
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(arg, SourceLocation::CurrentIfDebug()),
        ) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        // TODO(cbruni): support fast concatenation of DICTIONARY_ELEMENTS.
        if !JSObject::HasFastElements(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(arg, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        ) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        let array = DirectHandle::<JSArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(arg, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        if !IsSimpleArray(isolate, array) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        // The Array length is guaranteed to be <= kHalfOfMaxInt thus we won't
        // overflow.
        result_len = result_len.wrapping_add(Smi::ToUInt(
            JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ));
        // Throw an Error if we overflow the FixedArray limits
        if kMaxLength < result_len || FixedArray::kMaxLength < result_len {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kInvalidArrayLength)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
    }
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(ElementsAccessor::Concat(
        isolate,
        args,
        n_arguments as u32,
        result_len,
    ))
}

impl CppBuiltin {
    /// ES6 22.1.3.1 Array.prototype.concat
    pub unsafe fn ArrayConcat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 22.1.3.1 Array.prototype.concat
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ArrayConcat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ArrayConcat(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.receiver());
    let isolate_2 = isolate;
    if !Object::ToObject_JSAny_Handle(isolate, args.receiver(), c"Array.prototype.concat".as_ptr())
        .internal_To_T_const_85_94851::<JSAny>(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let _set_receiver_value_scope = rt::scoped(Arguments_ChangeValueScope::<1>::new(
        isolate,
        &raw mut args as *mut Arguments<1>,
        BuiltinArguments::kReceiverIndex,
        receiver.internal_op_deref_const_8c205().base,
    ));
    let mut result_array = DirectHandle::<JSArray>::new();
    // Avoid a real species read to avoid extra lookups to the array constructor
    if IsJSArray(receiver.internal_op_deref_const_8c205().base)
        && JSArray::HasArrayPrototype(
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSArray>(receiver, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        )
        && Protectors::IsArraySpeciesLookupChainIntact(isolate)
    {
        if Fast_ArrayConcat(isolate, &raw mut args).internal_ToHandle_T_const_282_87837(&raw mut result_array) {
            return Tagged_Object::new_TaggedImpl_1_usize(result_array.internal_op_deref_const_6bcd5().base.base);
        }
        if Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    // Reading @@species happens before anything else with a side effect, so
    // we can do it here to determine whether to take the fast path.
    let mut species = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !Object::ArraySpeciesConstructor(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut species) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    if species
        .internal_op_deref_const_1a7e3()
        .base
        .op_eq::<1>(Isolate::array_function(isolate).internal_op_deref_const_a21ff().base.base)
    {
        if Fast_ArrayConcat(isolate, &raw mut args).internal_ToHandle_T_const_282_87837(&raw mut result_array) {
            return Tagged_Object::new_TaggedImpl_1_usize(result_array.internal_op_deref_const_6bcd5().base.base);
        }
        if Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    Slow_ArrayConcat(&raw mut args, species, isolate)
}
