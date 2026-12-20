// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-typed-array.cc

use crate::imports::{
    atomic_base64_to_binary_safe, atomic_base64_to_binary_safe_u16_ptr, atomic_binary_to_base64,
    base64_length_from_binary, base64_to_binary_safe, base64_to_binary_safe_u16_ptr, binary_to_base64,
    maximal_binary_length_from_base64, maximal_binary_length_from_base64_u16_ptr,
};
use crate::include::v8_array_buffer::ArrayBufferBase;
use crate::include::v8_maybe::{
    Maybe, Maybe_ce25, Nothing_3cc5, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_11e2f,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::unique_ptr::{make_unique_usize, unique_ptr_i8_array};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{vector_a11f, vector_c426};
use crate::lib::initializer_list::initializer_list;
use crate::lib::third_party::simdutf::simdutf::{
    BASE64_EXTRA_BITS, BASE64_INPUT_REMAINDER, INVALID_BASE64_CHARACTER, OUTPUT_BUFFER_TOO_SMALL, SUCCESS,
    base64_default, base64_default_no_padding, base64_options, base64_url, base64_url_with_padding, error_code,
    last_chunk_handling_options, loose, result, stop_before_partial, strict,
};
use crate::lib::tuple::{tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b};
use crate::opaque::{InitializedFlagTag, SharedFlagTag};
use crate::src::base::atomicops::Relaxed_Memmove;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kExternalUint8Array, typed_array_access_mode};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::lib::tuple::{
    get_0_const_i8_ptr_0a76, get_0_const_i8_ptr_26dd, get_1_const_i8_ptr_7708, get_1_const_i8_ptr_c198,
    get_2_const_i8_ptr_08e6, get_2_const_i8_ptr_ac90,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Number, HandleScope, handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::elements_kind::IsBigIntTypedArrayElementsKind;
use crate::src::objects::heap_object::{IsJSTypedArray, IsString};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray, Uint8JSTypedArray};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{IsUint8JSTypedArray, IsUint8JSTypedArray_Tagged_HeapObject, Object};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::GetOptionsObject;
use crate::src::objects::simd::{ArrayBufferFromHex_const_u16, ArrayBufferFromHex_const_u8, Uint8ArrayToHex};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::{CompareCharsEqual_u16_i8, CompareCharsEqual_u8_i8};

// -----------------------------------------------------------------------------
// ES6 section 22.2 TypedArray Objects

// -----------------------------------------------------------------------------
// ES6 section 22.2 TypedArray Objects

/// ES6 section 22.2.3.1 get %TypedArray%.prototype.buffer
pub unsafe fn Builtin_Impl_TypedArrayPrototypeBuffer(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTypedArray(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"get %TypedArray%.prototype.buffer".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let typed_array = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTypedArray>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSTypedArray::GetBuffer(typed_array.internal_op_arrow_const_e867b().op_arrow(), isolate)
            .internal_op_deref_const_a21ff()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeBuffer(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 22.2 TypedArray Objects

        // ES6 section 22.2.3.1 get %TypedArray%.prototype.buffer
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeBuffer(args, isolate).base.ptr()
    }
}

pub unsafe fn CapRelativeIndex(relative: f64, minimum: isize, maximum: isize) -> isize {
    rt::f64_to_isize(if relative < 0.0 {
        rt::max(relative + maximum as f64, minimum as f64)
    } else {
        rt::min(relative, maximum as f64)
    })
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.copywithin
pub unsafe fn Builtin_Impl_TypedArrayPrototypeCopyWithin(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.copyWithin".as_ptr();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        method_name,
        typed_array_access_mode::kWrite,
    )
    .internal_To_T_const_289_0bbc7(&raw mut array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let len = JSTypedArray::GetLength(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as isize;
    let mut to: isize = 0;
    let mut from: isize = 0;
    let mut final_ = len;
    if args.length() > 1 {
        let mut num = 0.0f64;
        let isolate_3 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, args.at::<Object>(1)),
            &raw mut num,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        to = CapRelativeIndex(num, 0, len);
        if args.length() > 2 {
            let isolate_4 = isolate;
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &Object::IntegerValue_Object_Handle(isolate, args.at::<Object>(2)),
                &raw mut num,
            ) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                );
            }
            from = CapRelativeIndex(num, 0, len);
            let end = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
            if !IsUndefined(end.internal_op_deref_const_1a7e3()) {
                let isolate_5 = isolate;
                if !Maybe::<f64>::v8_To_T_const_78c1d(
                    &Object::IntegerValue_Object_DirectHandle(isolate, end),
                    &raw mut num,
                ) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                    );
                }
                final_ = CapRelativeIndex(num, 0, len);
            }
        }
    }
    let mut count = final_.wrapping_sub(from).min(len.wrapping_sub(to));
    if count <= 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base);
    }
    // TypedArray buffer may have been transferred/detached during parameter
    // processing above.
    if JSArrayBufferView::WasDetached(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) {
        let isolate_6 = isolate;
        return Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_6),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    }
    if JSArrayBufferView::is_backed_by_rab(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) {
        let mut out_of_bounds = false;
        let new_len = JSTypedArray::GetLengthOrOutOfBounds(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut out_of_bounds,
        ) as isize;
        if out_of_bounds {
            let message = message_template::kTypedArrayOOBErrorOperation;
            let operation = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    allocation_type::kYoung,
                ),
            );
            let isolate_7 = isolate;
            return Isolate::Throw(
                isolate_7,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_7),
                        message,
                        operation,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        if new_len < len {
            // We don't need to account for growing, since we only copy an already
            // determined number of elements and growing won't change it. If to >
            // new_len or from > new_len, the count below will be < 0, so we don't
            // need to check them separately.
            if final_ > new_len {
                final_ = new_len;
            }
            count = final_.wrapping_sub(from).min(new_len.wrapping_sub(to));
            if count <= 0 {
                return Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base);
            }
        }
    }
    // Ensure processed indexes are within array bounds
    let element_size = JSTypedArray::element_size(array.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // To prevent `to` and `from` making it out of the guard region by changing
    // element size after capping, it suffices to check that the current element
    // size using the original length is still within the max byte length.
    // As, both `to` and `from` were already capped based on the original length.
    let _cmp = CmpLEImpl_usize_usize(element_size.wrapping_mul(len as usize), ArrayBufferBase::kMaxByteLength);
    rt::check!(_cmp, V8_Fatal, c"element_size * len <= ArrayBuffer::kMaxByteLength");
    to = to.wrapping_mul(element_size as isize);
    from = from.wrapping_mul(element_size as isize);
    count = count.wrapping_mul(element_size as isize);
    let data = JSTypedArray::DataPtr(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8;
    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
        .op_arrow(),
    )) {
        Relaxed_Memmove(data.offset(to) as *mut i8, data.offset(from) as *const i8, count as usize);
    } else {
        rt::memmove(data.offset(to) as *mut rt::c_void, data.offset(from) as *const rt::c_void, count as usize);
    }
    Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeCopyWithin(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.copywithin
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeCopyWithin(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.fill
pub unsafe fn Builtin_Impl_TypedArrayPrototypeFill(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    // 2. Let taRecord be ? ValidateTypedArray(O, seq-cst).
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.fill".as_ptr();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        method_name,
        typed_array_access_mode::kWrite,
    )
    .internal_To_T_const_289_0bbc7(&raw mut array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let kind =
        JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    // 3. Let len be TypedArrayLength(taRecord).
    let len = JSTypedArray::GetLength(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as isize;
    let mut obj_value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if IsBigIntTypedArrayElementsKind(kind) {
        // 4. If O.[[ContentType]] is bigint, set value to ? ToBigInt(value).
        let isolate_3 = isolate;
        if !BigInt::FromObject_DirectHandle(isolate, obj_value)
            .internal_To_T_const_289_76f8d::<Object>(&raw mut obj_value)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    } else {
        // 5. Otherwise, set value to ? ToNumber(value).
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, obj_value)
            .internal_To_T_const_289_76f8d::<Object>(&raw mut obj_value)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
    }
    let mut start: isize = 0;
    let mut end = len;
    if args.length() > 2 {
        // 6. Let relativeStart be ? ToIntegerOrInfinity(start).
        let mut num = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
        let mut double_num = 0.0f64;
        let isolate_5 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_DirectHandle(isolate, num),
            &raw mut double_num,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        // 7. If relativeStart = -∞, let startIndex be 0.
        // 8. Else if relativeStart < 0, let startIndex be max(len + relativeStart,
        //    0).
        // 9. Else, let startIndex be min(relativeStart, len).
        start = CapRelativeIndex(double_num, 0, len);
        // 10. If end is undefined, let relativeEnd be len; else let relativeEnd be
        //     ? ToIntegerOrInfinity(end).
        num = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
        if !IsUndefined(num.internal_op_deref_const_1a7e3()) {
            // 11. If relativeEnd = -∞, let endIndex be 0.
            // 12. Else if relativeEnd < 0, let endIndex be max(len + relativeEnd, 0).
            // 13. Else, let endIndex be min(relativeEnd, len).
            let isolate_6 = isolate;
            if !Maybe::<f64>::v8_To_T_const_78c1d(
                &Object::IntegerValue_Object_DirectHandle(isolate, num),
                &raw mut double_num,
            ) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                );
            }
            end = CapRelativeIndex(double_num, 0, len);
        }
    }
    // 14. Set taRecord to MakeTypedArrayWithBufferWitnessRecord(O, seq-cst).
    // 15. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    // exception.
    if JSArrayBufferView::WasDetached(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) {
        let isolate_7 = isolate;
        return Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_7),
                    message_template::kTypedArrayDetachedErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    }
    if JSArrayBufferView::IsVariableLength(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) {
        if JSTypedArray::IsOutOfBounds(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let message = message_template::kTypedArrayOOBErrorOperation;
            let operation = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    allocation_type::kYoung,
                ),
            );
            let isolate_8 = isolate;
            return Isolate::Throw(
                isolate_8,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_8),
                        message,
                        operation,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // 16. Set len to TypedArrayLength(taRecord).
        // 17. Set endIndex to min(endIndex, len).
        end = end.min(JSTypedArray::GetLength(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as isize);
    }
    let count = end.wrapping_sub(start);
    if count <= 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base);
    }
    // Ensure processed indexes are within array bounds
    // 19. Repeat, while k < endIndex,
    //  a. Let Pk be ! ToString(𝔽(k)).
    //   b. Perform ! Set(O, Pk, value, true).
    //   c. Set k to k + 1.
    // 20. Return O.
    let mut result = DirectHandle::<Object>::new();
    let isolate_9 = isolate;
    let this_1 = ElementsAccessor::ForKind(kind);
    if !((**(this_1 as *const *const ElementsAccessor_vtable)).Fill)(
        this_1,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSTypedArray>(array)),
        rt::same_bytes(obj_value),
        start as usize,
        end as usize,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.fill
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeFill(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.includes
pub unsafe fn Builtin_Impl_TypedArrayPrototypeIncludes(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.includes".as_ptr();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        method_name,
        typed_array_access_mode::kRead,
    )
    .internal_To_T_const_289_0bbc7(&raw mut array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if args.length() < 2 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let len = JSTypedArray::GetLength(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as isize;
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let mut index: isize = 0;
    if args.length() > 2 {
        let mut num = 0.0f64;
        let isolate_3 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, args.at::<Object>(2)),
            &raw mut num,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        index = CapRelativeIndex(num, 0, len);
    }
    let search_element = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let elements =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let result: Maybe<bool> = ((**(elements as *const *const ElementsAccessor_vtable)).IncludesValue)(
        elements,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSTypedArray>(array)),
        rt::same_bytes(search_element),
        index as usize,
        len as usize,
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeIncludes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.includes
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeIncludes(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.indexof
pub unsafe fn Builtin_Impl_TypedArrayPrototypeIndexOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.indexOf".as_ptr();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        method_name,
        typed_array_access_mode::kRead,
    )
    .internal_To_T_const_289_0bbc7(&raw mut array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let len = JSTypedArray::GetLength(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as isize;
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    let mut index: isize = 0;
    if args.length() > 2 {
        let mut num = 0.0f64;
        let isolate_3 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, args.at::<Object>(2)),
            &raw mut num,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        index = CapRelativeIndex(num, 0, len);
    }
    if JSArrayBufferView::WasDetached(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    if JSArrayBufferView::IsVariableLength(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) && JSTypedArray::IsOutOfBounds(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    let search_element = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let elements =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let result: Maybe<isize> = ((**(elements as *const *const ElementsAccessor_vtable)).IndexOfValue)(
        elements,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSTypedArray>(array)),
        rt::same_bytes(search_element),
        index as usize,
        len as usize,
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    FactoryBase::<Factory>::NewNumberFromInt64_0(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        Maybe::<isize>::v8_FromJust_const_fc48b(&raw const result),
    )
    .internal_op_deref_const_8c205()
    .base
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.indexof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeIndexOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.lastindexof
pub unsafe fn Builtin_Impl_TypedArrayPrototypeLastIndexOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.lastIndexOf".as_ptr();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        method_name,
        typed_array_access_mode::kRead,
    )
    .internal_To_T_const_289_0bbc7(&raw mut array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let len = JSTypedArray::GetLength(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as isize;
    if len == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    let mut index = len.wrapping_sub(1);
    if args.length() > 2 {
        let mut num = 0.0f64;
        let isolate_3 = isolate;
        if !Maybe::<f64>::v8_To_T_const_78c1d(
            &Object::IntegerValue_Object_Handle(isolate, args.at::<Object>(2)),
            &raw mut num,
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        // Set a negative value (-1) for returning -1 if num is negative and
        // len + num is still negative. Upper bound is len - 1.
        index = CapRelativeIndex(num, -1, len).min(len.wrapping_sub(1));
    }
    if index < 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    if JSArrayBufferView::WasDetached(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    if JSArrayBufferView::IsVariableLength(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
    ) && JSTypedArray::IsOutOfBounds(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base);
    }
    let search_element = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let elements =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    let result: Maybe<isize> = ((**(elements as *const *const ElementsAccessor_vtable)).LastIndexOfValue)(
        elements,
        rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSTypedArray>(array)),
        rt::same_bytes(search_element),
        index as usize,
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    FactoryBase::<Factory>::NewNumberFromInt64_0(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        Maybe::<isize>::v8_FromJust_const_fc48b(&raw const result),
    )
    .internal_op_deref_const_8c205()
    .base
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeLastIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.lastindexof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeLastIndexOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.reverse
pub unsafe fn Builtin_Impl_TypedArrayPrototypeReverse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.reverse".as_ptr();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        method_name,
        typed_array_access_mode::kWrite,
    )
    .internal_To_T_const_289_0bbc7(&raw mut array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let elements =
        JSObject::GetElementsAccessor(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject);
    ((**(elements as *const *const ElementsAccessor_vtable)).Reverse)(
        elements,
        rt::same_bytes(internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSTypedArray>(
            array.internal_op_deref_const_6bcd5(),
        )),
    );
    Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeReverse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.reverse
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TypedArrayPrototypeReverse(args, isolate).base.ptr()
    }
}

pub unsafe fn SimdutfBase64OptionsVector(ret: *mut vector_c426) {
    vector_c426::__Cr_ctor_T_05a4d(
        ret,
        initializer_list::<tuple_const_i8_ptr_601b> {
            __begin_: &[
                tuple_const_i8_ptr_601b::new_i8_array_ref_i32_ref_base64_options_ref_617::<7>(
                    c"base64".as_ptr() as *const [i8; 7],
                    6,
                    base64_default,
                ),
                tuple_const_i8_ptr_601b::new_i8_array_ref_i32_ref_base64_options_ref_617::<10>(
                    c"base64url".as_ptr() as *const [i8; 10],
                    9,
                    base64_url,
                ),
            ] as *const [tuple_const_i8_ptr_601b; 2] as *const tuple_const_i8_ptr_601b,
            __size_: 2,
        },
    );
}

pub unsafe fn SimdutfLastChunkHandlingOptionsVector(ret: *mut vector_a11f) {
    vector_a11f::__Cr_ctor_T_05a4d(
        ret,
        initializer_list::<tuple_const_i8_ptr_0dbc> {
            __begin_: &[
                tuple_const_i8_ptr_0dbc::new_i8_array_ref_i32_ref_last_chunk_handling_option::<6>(
                    c"loose".as_ptr() as *const [i8; 6],
                    5,
                    loose,
                ),
                tuple_const_i8_ptr_0dbc::new_i8_array_ref_i32_ref_last_chunk_handling_option::<7>(
                    c"strict".as_ptr() as *const [i8; 7],
                    6,
                    strict,
                ),
                tuple_const_i8_ptr_0dbc::new_i8_array_ref_i32_ref_last_chunk_handling_option::<20>(
                    c"stop-before-partial".as_ptr() as *const [i8; 20],
                    19,
                    stop_before_partial,
                ),
            ] as *const [tuple_const_i8_ptr_0dbc; 3] as *const tuple_const_i8_ptr_0dbc,
            __size_: 3,
        },
    );
}

pub unsafe fn MapOptionToEnum_base64_options(
    isolate: *mut Isolate,
    mut option_string: DirectHandle<String_>,
    allowed_options: *const vector_c426,
) -> Maybe<usize> {
    option_string = String_::Flatten_String__DirectHandle(isolate, option_string, allocation_type::kYoung);
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut option_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut option_content,
            option_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const option_content) {
            let option_string_to_compare = String__FlatContent::ToOneByteVector(&raw const option_content).data();
            let length = String__FlatContent::ToOneByteVector(&raw const option_content).size();
            let mut begin_1 = vector_c426::begin_const(allowed_options);
            let end_1 = vector_c426::end_const(allowed_options);
            while !__Cr_op_eq_T_T_1f82b::<tuple_const_i8_ptr_601b>(begin_1, end_1) {
                let parts = begin_1.op_deref();
                let str_val = get_0_const_i8_ptr_0a76(parts);
                let str_size = get_1_const_i8_ptr_7708(parts);
                let enum_val = get_2_const_i8_ptr_ac90(parts);
                if *str_size == length && CompareCharsEqual_u8_i8(option_string_to_compare, *str_val, *str_size) {
                    return v8_Just_T_140_d378b::<base64_options>(*enum_val);
                }
                __wrap_iter::<*const tuple_const_i8_ptr_601b>::__Cr_op_inc_9f5ff(&raw mut begin_1);
            }
        } else {
            let option_string_to_compare = String__FlatContent::ToUC16Vector(&raw const option_content).data();
            let length = String__FlatContent::ToUC16Vector(&raw const option_content).size();
            let mut begin_2 = vector_c426::begin_const(allowed_options);
            let end_2 = vector_c426::end_const(allowed_options);
            while !__Cr_op_eq_T_T_1f82b::<tuple_const_i8_ptr_601b>(begin_2, end_2) {
                let parts_2 = begin_2.op_deref();
                let str_val = get_0_const_i8_ptr_0a76(parts_2);
                let str_size = get_1_const_i8_ptr_7708(parts_2);
                let enum_val = get_2_const_i8_ptr_ac90(parts_2);
                if *str_size == length && CompareCharsEqual_u16_i8(option_string_to_compare, *str_val, *str_size) {
                    return v8_Just_T_140_d378b::<base64_options>(*enum_val);
                }
                __wrap_iter::<*const tuple_const_i8_ptr_601b>::__Cr_op_inc_9f5ff(&raw mut begin_2);
            }
        }
    }
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                Isolate::factory(isolate),
                message_template::kInvalidOption,
                option_string,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_135_11e2f()
}

pub unsafe fn MapOptionToEnum_last_chunk_handling_options(
    isolate: *mut Isolate,
    mut option_string: DirectHandle<String_>,
    allowed_options: *const vector_a11f,
) -> Maybe<usize> {
    option_string = String_::Flatten_String__DirectHandle(isolate, option_string, allocation_type::kYoung);
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut option_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut option_content,
            option_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const option_content) {
            let option_string_to_compare = String__FlatContent::ToOneByteVector(&raw const option_content).data();
            let length = String__FlatContent::ToOneByteVector(&raw const option_content).size();
            let mut begin_1 = vector_a11f::begin_const(allowed_options);
            let end_1 = vector_a11f::end_const(allowed_options);
            while !__Cr_op_eq_T_T_1f82b::<tuple_const_i8_ptr_0dbc>(begin_1, end_1) {
                let parts = begin_1.op_deref();
                let str_val = get_0_const_i8_ptr_26dd(parts);
                let str_size = get_1_const_i8_ptr_c198(parts);
                let enum_val = get_2_const_i8_ptr_08e6(parts);
                if *str_size == length && CompareCharsEqual_u8_i8(option_string_to_compare, *str_val, *str_size) {
                    return v8_Just_T_140_d378b::<last_chunk_handling_options>(*enum_val);
                }
                __wrap_iter::<*const tuple_const_i8_ptr_0dbc>::__Cr_op_inc_9f5ff(&raw mut begin_1);
            }
        } else {
            let option_string_to_compare = String__FlatContent::ToUC16Vector(&raw const option_content).data();
            let length = String__FlatContent::ToUC16Vector(&raw const option_content).size();
            let mut begin_2 = vector_a11f::begin_const(allowed_options);
            let end_2 = vector_a11f::end_const(allowed_options);
            while !__Cr_op_eq_T_T_1f82b::<tuple_const_i8_ptr_0dbc>(begin_2, end_2) {
                let parts_2 = begin_2.op_deref();
                let str_val = get_0_const_i8_ptr_26dd(parts_2);
                let str_size = get_1_const_i8_ptr_c198(parts_2);
                let enum_val = get_2_const_i8_ptr_08e6(parts_2);
                if *str_size == length && CompareCharsEqual_u16_i8(option_string_to_compare, *str_val, *str_size) {
                    return v8_Just_T_140_d378b::<last_chunk_handling_options>(*enum_val);
                }
                __wrap_iter::<*const tuple_const_i8_ptr_0dbc>::__Cr_op_inc_9f5ff(&raw mut begin_2);
            }
        }
    }
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                Isolate::factory(isolate),
                message_template::kInvalidOption,
                option_string,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_135_11e2f()
}

pub unsafe fn HandleOptionsBag(isolate: *mut Isolate, options: DirectHandle<Object>) -> Maybe_ce25 {
    let mut alphabet: base64_options = 0;
    let mut last_chunk_handling: last_chunk_handling_options = 0;
    // 1. Let alphabet be ? Get(opts, "alphabet").
    let mut opt_alphabet = DirectHandle::<Object>::new();
    if !JSObject::ReadFromOptionsBag(
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_alphabet_string_11d1e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        isolate,
    )
    .internal_To_T_const_289_0bbc7(&raw mut opt_alphabet)
    {
        return Nothing_3cc5();
    }
    // 2. If alphabet is undefined, set alphabet to "base64".
    if IsUndefined(opt_alphabet.internal_op_deref_const_1a7e3()) {
        alphabet = base64_default;
    } else if !IsString(opt_alphabet.internal_op_deref_const_1a7e3()) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kInvalidOption,
                    opt_alphabet,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Nothing_3cc5();
    } else {
        // 3. If alphabet is neither "base64" nor "base64url", throw a TypeError
        //    exception.
        let alphabet_string =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(opt_alphabet, SourceLocation::CurrentIfDebug());
        if {
            rt::temp!(t_1, vector_c426);
            SimdutfBase64OptionsVector(t_1.p());
            !Maybe::<usize>::v8_To_T_const_78c1d(
                &MapOptionToEnum_base64_options(isolate, alphabet_string, t_1.live()),
                &raw mut alphabet,
            )
        } {
            return Nothing_3cc5();
        }
    }
    // 4. Let lastChunkHandling be ? Get(opts, "lastChunkHandling").
    let mut opt_last_chunk_handling = DirectHandle::<Object>::new();
    if !JSObject::ReadFromOptionsBag(
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_last_chunk_handling_string_cb7a6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        isolate,
    )
    .internal_To_T_const_289_0bbc7(&raw mut opt_last_chunk_handling)
    {
        return Nothing_3cc5();
    }
    // 5. If lastChunkHandling is undefined, set lastChunkHandling to "loose".
    if IsUndefined(opt_last_chunk_handling.internal_op_deref_const_1a7e3()) {
        last_chunk_handling = loose;
    } else if !IsString(opt_last_chunk_handling.internal_op_deref_const_1a7e3()) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kInvalidOption,
                    opt_last_chunk_handling,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Nothing_3cc5();
    } else {
        // 6. If lastChunkHandling is not one of "loose", "strict", or
        //     "stop-before-partial", throw a TypeError exception.
        let last_chunk_handling_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
            opt_last_chunk_handling,
            SourceLocation::CurrentIfDebug(),
        );
        if {
            rt::temp!(t_2, vector_a11f);
            SimdutfLastChunkHandlingOptionsVector(t_2.p());
            !Maybe::<usize>::v8_To_T_const_78c1d(
                &MapOptionToEnum_last_chunk_handling_options(isolate, last_chunk_handling_string, t_2.live()),
                &raw mut last_chunk_handling,
            )
        } {
            return Nothing_3cc5();
        }
    }
    v8_Just_T_148_b0ff5::<pair<usize, usize>>(
        __Cr_make_pair_T_T_525_9be21::<base64_options, last_chunk_handling_options>(alphabet, last_chunk_handling),
    )
}

pub unsafe fn ToMessageTemplate(error: error_code) -> MessageTemplate {
    match error {
        INVALID_BASE64_CHARACTER => message_template::kInvalidBase64Character,
        BASE64_INPUT_REMAINDER => message_template::kBase64InputRemainder,
        BASE64_EXTRA_BITS => message_template::kBase64ExtraBits,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn ArrayBufferFromBase64_const_i8_ptr(
    input_vector: *const i8,
    input_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    simd_result: *mut result,
    output_length: *mut usize,
) -> unique_ptr_i8_array {
    *output_length = maximal_binary_length_from_base64(input_vector, input_length);
    let mut output = make_unique_usize::<i8>(*output_length);
    let _output = rt::guard(&raw mut output);
    *simd_result = base64_to_binary_safe(
        input_vector,
        input_length,
        output.get(),
        output_length,
        alphabet,
        last_chunk_handling,
        /* decode_up_to_bad_char */ true,
    );
    core::mem::forget(_output);
    output
}

pub unsafe fn ArrayBufferFromBase64_const_u16_ptr(
    input_vector: *const u16,
    input_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    simd_result: *mut result,
    output_length: *mut usize,
) -> unique_ptr_i8_array {
    *output_length = maximal_binary_length_from_base64_u16_ptr(input_vector, input_length);
    let mut output = make_unique_usize::<i8>(*output_length);
    let _output = rt::guard(&raw mut output);
    *simd_result = base64_to_binary_safe_u16_ptr(
        input_vector,
        input_length,
        output.get(),
        output_length,
        alphabet,
        last_chunk_handling,
        /* decode_up_to_bad_char */ true,
    );
    core::mem::forget(_output);
    output
}

pub unsafe fn ArrayBufferSetFromBase64_const_i8_ptr(
    input_vector: *const i8,
    input_length: usize,
    array_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    typed_array: DirectHandle<JSTypedArray>,
    output_length: *mut usize,
) -> result {
    *output_length = array_length;
    let simd_result: result = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(
            typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
        .op_arrow(),
    )) {
        atomic_base64_to_binary_safe(
            input_vector,
            input_length,
            JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    } else {
        base64_to_binary_safe(
            input_vector,
            input_length,
            JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    };
    simd_result
}

pub unsafe fn ArrayBufferSetFromBase64_const_u16_ptr(
    input_vector: *const u16,
    input_length: usize,
    array_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    typed_array: DirectHandle<JSTypedArray>,
    output_length: *mut usize,
) -> result {
    *output_length = array_length;
    let simd_result: result = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(
            typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
        .op_arrow(),
    )) {
        atomic_base64_to_binary_safe_u16_ptr(
            input_vector,
            input_length,
            JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    } else {
        base64_to_binary_safe_u16_ptr(
            input_vector,
            input_length,
            JSTypedArray::DataPtr(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    };
    simd_result
}

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.frombase64
pub unsafe fn Builtin_Impl_Uint8ArrayFromBase64(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kUint8ArrayToFromBase64AndHex);
    // 1. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !IsString(input.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kArgumentIsNonString,
                    FactoryBase::<Factory>::internal_input_string_e9aa9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let input_string = String_::Flatten_String__DirectHandle(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(input, SourceLocation::CurrentIfDebug()),
        allocation_type::kYoung,
    );
    // 2. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut options = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !GetOptionsObject(isolate, input_options, Builtin_Impl_Uint8ArrayFromBase64_method_name.p() as *const i8)
        .internal_To_T_const_289_76f8d::<Object>(&raw mut options)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // Steps 3-8 handled in HandleOptionsBag
    let mut options_pair = pair::<usize, usize>::__Cr_new_134_cc165();
    let isolate_4 = isolate;
    if !Maybe_ce25::To_pair_base64_options_1346_ptr(&HandleOptionsBag(isolate, options), &raw mut options_pair) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    // 9. Let result be ? FromBase64(string, alphabet, lastChunkHandling).
    let mut output_length: usize = 0;
    let mut simd_result = result::new();
    let mut buffer = DirectHandle::<JSArrayBuffer>::new();
    let mut output = unique_ptr_i8_array::__Cr_new_435_2f58f();
    let _output = rt::guard(&raw mut output);
    let input_length: usize;
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut input_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut input_content,
            input_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const input_content) {
            let input_vector = String__FlatContent::ToOneByteVector(&raw const input_content).data();
            input_length = String__FlatContent::ToOneByteVector(&raw const input_content).size();
            unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                &raw mut output,
                &mut rt::scoped(ArrayBufferFromBase64_const_i8_ptr(
                    input_vector as *const i8,
                    input_length,
                    options_pair.first,
                    options_pair.second,
                    &raw mut simd_result,
                    &raw mut output_length,
                ))
                .0,
            );
        } else {
            let input_vector = String__FlatContent::ToUC16Vector(&raw const input_content).data();
            input_length = String__FlatContent::ToUC16Vector(&raw const input_content).size();
            unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                &raw mut output,
                &mut rt::scoped(ArrayBufferFromBase64_const_u16_ptr(
                    input_vector,
                    input_length,
                    options_pair.first,
                    options_pair.second,
                    &raw mut simd_result,
                    &raw mut output_length,
                ))
                .0,
            );
        }
    }
    let result_buffer =
        MaybeDirectHandle::<JSArrayBuffer>::internal_new_T_271_1b3f5(Factory::NewJSArrayBufferAndBackingStore(
            Isolate::factory(isolate),
            output_length,
            StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
            allocation_type::kYoung,
        ));
    if !result_buffer.internal_ToHandle_T_const_282_87837(&raw mut buffer) {
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_5),
                    message_template::kOutOfMemory,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayFromBase64_method_name.p() as *const i8,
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
    }
    rt::memcpy(
        JSArrayBuffer::backing_store(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        output.get() as *const rt::c_void,
        output_length,
    );
    // 10. If result.[[Error]] is not none, then
    //    a. Throw result.[[Error]].
    if simd_result.error != SUCCESS {
        let isolate_6 = isolate;
        return Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError(Isolate::factory(isolate_6), ToMessageTemplate(simd_result.error))
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 11. Let resultLength be the length of result.[[Bytes]].
    // 12. Let ta be ? AllocateTypedArray("Uint8Array", %Uint8Array%,
    //     "%Uint8Array.prototype%", resultLength).
    // 13. Set the value at each index of
    //     ta.[[ViewedArrayBuffer]].[[ArrayBufferData]] to the value at the
    //     corresponding index of result.[[Bytes]].
    // 14. Return ta.
    let result_typed_array = DirectHandle::<JSTypedArray>::internal_new_T_674_f08ef(Factory::NewJSTypedArray(
        Isolate::factory(isolate),
        kExternalUint8Array,
        buffer,
        0,
        output_length,
        false,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result_typed_array.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayFromBase64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.frombase64
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Uint8ArrayFromBase64(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_Uint8ArrayFromBase64_method_name: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"Uint8Array.fromBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfrombase64
pub unsafe fn Builtin_Impl_Uint8ArrayPrototypeSetFromBase64(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kUint8ArrayToFromBase64AndHex);
    // 1. Let into be the this value.
    // 2. Perform ? ValidateUint8Array(into, write).
    let mut uint8array = DirectHandle::<JSTypedArray>::new();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        Builtin_Impl_Uint8ArrayPrototypeSetFromBase64_method_name.p() as *const i8,
        typed_array_access_mode::kWrite,
    )
    .internal_To_T_const_289_0bbc7(&raw mut uint8array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if !IsUint8JSTypedArray_Tagged_HeapObject(uint8array.internal_op_deref_const_6bcd5().base) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSTypedArray>(
                    Isolate::factory(isolate_3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeSetFromBase64_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    uint8array,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !IsString(input.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate_4),
                    message_template::kArgumentIsNonString,
                    FactoryBase::<Factory>::internal_input_string_e9aa9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let input_string = String_::Flatten_String__DirectHandle(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(input, SourceLocation::CurrentIfDebug()),
        allocation_type::kYoung,
    );
    // 4. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut options = DirectHandle::<Object>::new();
    let isolate_5 = isolate;
    if !GetOptionsObject(
        isolate,
        input_options,
        Builtin_Impl_Uint8ArrayPrototypeSetFromBase64_method_name.p() as *const i8,
    )
    .internal_To_T_const_289_76f8d::<Object>(&raw mut options)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    // Steps 5-10 handled in HandleOptionsBag
    let mut options_pair = pair::<usize, usize>::__Cr_new_134_cc165();
    let isolate_6 = isolate;
    if !Maybe_ce25::To_pair_base64_options_1346_ptr(&HandleOptionsBag(isolate, options), &raw mut options_pair) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    // 11. Let taRecord be MakeTypedArrayWithBufferWitnessRecord(into, seq-cst).
    // 12. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    //     exception.
    // 13. Let byteLength be TypedArrayLength(taRecord).
    let mut out_of_bounds = false;
    let array_length = JSTypedArray::GetLengthOrOutOfBounds(
        uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw mut out_of_bounds,
    );
    if out_of_bounds
        || JSArrayBufferView::WasDetached(
            uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
    {
        let isolate_7 = isolate;
        return Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_7),
                    message_template::kTypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeSetFromBase64_method_name.p() as *const i8,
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
    }
    // If the receiver has length of 0, we should return early
    // with 0 bytes read and 0 bytes write.
    if array_length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewJSUint8ArraySetFromResult(
                Isolate::factory(isolate),
                DirectHandle_Number::internal_new_T_674_84c5b::<Smi>(handle_Smi(Smi::zero(), isolate)),
                DirectHandle_Number::internal_new_T_674_84c5b::<Smi>(handle_Smi(Smi::zero(), isolate)),
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        );
    }
    // 14. Let result be FromBase64(string, alphabet, lastChunkHandling,
    //     byteLength).
    // 15. Let bytes be result.[[Bytes]].
    // 16. Let written be the length of bytes.
    // 17. NOTE: FromBase64 does not invoke any user code, so the ArrayBuffer
    //     backing into cannot have been detached or shrunk.
    let mut output_length: usize = 0;
    let input_length: usize;
    let simd_result: result;
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut input_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut input_content,
            input_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const input_content) {
            let input_vector = String__FlatContent::ToOneByteVector(&raw const input_content).data();
            input_length = String__FlatContent::ToOneByteVector(&raw const input_content).size();
            simd_result = ArrayBufferSetFromBase64_const_i8_ptr(
                input_vector as *const i8,
                input_length,
                array_length,
                options_pair.first,
                options_pair.second,
                uint8array,
                &raw mut output_length,
            );
        } else {
            let input_vector = String__FlatContent::ToUC16Vector(&raw const input_content).data();
            input_length = String__FlatContent::ToUC16Vector(&raw const input_content).size();
            simd_result = ArrayBufferSetFromBase64_const_u16_ptr(
                input_vector,
                input_length,
                array_length,
                options_pair.first,
                options_pair.second,
                uint8array,
                &raw mut output_length,
            );
        }
    }
    // 18. Assert: written ≤ byteLength.
    // 19. Perform SetUint8ArrayBytes(into, bytes).
    // already done in ArrayBufferSetFromBase64.

    // 20. If result.[[Error]] is not none, then
    //    a. Throw result.[[Error]].
    // the typed array length may be less than the required output length. In that
    // case, the result has written in typed array to the available length and
    // we should not throw here.
    if simd_result.error != SUCCESS && simd_result.error != OUTPUT_BUFFER_TOO_SMALL {
        let isolate_8 = isolate;
        return Isolate::Throw(
            isolate_8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError(Isolate::factory(isolate_8), ToMessageTemplate(simd_result.error))
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 21. Let resultObject be OrdinaryObjectCreate(%Object.prototype%).
    // 22. Perform ! CreateDataPropertyOrThrow(resultObject, "read",
    //     𝔽(result.[[Read]])).
    // 23. Perform ! CreateDataPropertyOrThrow(resultObject, "written",
    //     𝔽(written)).
    // 24. Return resultObject.
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSUint8ArraySetFromResult(
            Isolate::factory(isolate),
            FactoryBase::<Factory>::NewNumberFromSize_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                simd_result.count,
            ),
            FactoryBase::<Factory>::NewNumberFromSize_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                output_length,
            ),
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeSetFromBase64(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfrombase64
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Uint8ArrayPrototypeSetFromBase64(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_Uint8ArrayPrototypeSetFromBase64_method_name: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.setFromBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tobase64
pub unsafe fn Builtin_Impl_Uint8ArrayPrototypeToBase64(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kUint8ArrayToFromBase64AndHex);
    // 1. Let O be the this value.
    // 2. Perform ? ValidateUint8Array(O).
    if !IsUint8JSTypedArray(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeToBase64_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let uint8array = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, Uint8JSTypedArray>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut options = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !GetOptionsObject(isolate, input_options, Builtin_Impl_Uint8ArrayPrototypeToBase64_method_name.p() as *const i8)
        .internal_To_T_const_289_76f8d::<Object>(&raw mut options)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 4. Let alphabet be ? Get(opts, "alphabet").
    let mut opt_alphabet = DirectHandle::<Object>::new();
    let isolate_4 = isolate;
    if !JSObject::ReadFromOptionsBag(
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_alphabet_string_11d1e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        isolate,
    )
    .internal_To_T_const_289_0bbc7(&raw mut opt_alphabet)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    // 5. If alphabet is undefined, set alphabet to "base64".
    let mut alphabet: base64_options = 0;
    if IsUndefined(opt_alphabet.internal_op_deref_const_1a7e3()) {
        alphabet = base64_default;
    } else if !IsString(opt_alphabet.internal_op_deref_const_1a7e3()) {
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_5),
                    message_template::kInvalidOption,
                    opt_alphabet,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    } else {
        // 6. If alphabet is neither "base64" nor "base64url", throw a TypeError
        // exception.
        let alphabet_string =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(opt_alphabet, SourceLocation::CurrentIfDebug());
        let isolate_6 = isolate;
        if {
            rt::temp!(t_1, vector_c426);
            SimdutfBase64OptionsVector(t_1.p());
            !Maybe::<usize>::v8_To_T_const_78c1d(
                &MapOptionToEnum_base64_options(isolate, alphabet_string, t_1.live()),
                &raw mut alphabet,
            )
        } {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
    }
    // 7. Let omitPadding be ToBoolean(? Get(opts, "omitPadding")).
    let mut omit_padding_object = DirectHandle::<Object>::new();
    let mut omit_padding = false;
    let isolate_7 = isolate;
    if !JSObject::ReadFromOptionsBag(
        options,
        DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"omitPadding".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        isolate,
    )
    .internal_To_T_const_289_0bbc7(&raw mut omit_padding_object)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
        );
    }
    if Object::BooleanValue::<Isolate>(omit_padding_object.internal_op_deref_const_1a7e3(), isolate) {
        omit_padding = true;
    }
    let mut out_of_bounds = false;
    let length = JSTypedArray::GetLengthOrOutOfBounds(
        uint8array.internal_op_arrow_const_e867b().op_arrow() as *const JSTypedArray,
        &raw mut out_of_bounds,
    );
    if out_of_bounds
        || JSArrayBufferView::WasDetached(
            uint8array.internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
    {
        let isolate_8 = isolate;
        return Isolate::Throw(
            isolate_8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_8),
                    message_template::kTypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeToBase64_method_name.p() as *const i8,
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
    }
    if alphabet == base64_default && omit_padding == true {
        alphabet = base64_default_no_padding;
    } else if alphabet == base64_url && omit_padding == false {
        alphabet = base64_url_with_padding;
    }
    let output_length = base64_length_from_binary(length, alphabet);
    if output_length > String_::kMaxLength as usize {
        let isolate_9 = isolate;
        return Isolate::Throw(
            isolate_9,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_9), message_template::kInvalidStringLength)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if output_length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        );
    }
    let mut output = DirectHandle::<SeqOneByteString>::new();
    let isolate_10 = isolate;
    if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        output_length as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    )
    .internal_To_T_const_85_50569(&raw mut output)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_10).exception().base.base.base,
        );
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    // 8. Let toEncode be ? GetUint8ArrayBytes(O).
    // 9. If alphabet is "base64", then
    //    a. Let outAscii be the sequence of code points which results from
    //    encoding toEncode according to the base64 encoding specified in
    //    section 4 of RFC 4648. Padding is included if and only if omitPadding
    //    is false.
    // 10. Else,
    //    a. Assert: alphabet is "base64url".
    //    b. Let outAscii be the sequence of code points which results from
    //    encoding toEncode according to the base64url encoding specified in
    //    section 5 of RFC 4648. Padding is included if and only if omitPadding
    //    is false.
    // 11. Return CodePointsToString(outAscii).

    let simd_result_size: usize = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(uint8array.internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView)
            .op_arrow(),
    )) {
        atomic_binary_to_base64(
            JSTypedArray::DataPtr(uint8array.internal_op_arrow_const_e867b().op_arrow() as *mut JSTypedArray)
                as *const i8,
            length,
            SeqOneByteString::GetChars(output.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc) as *mut i8,
            alphabet,
        )
    } else {
        binary_to_base64(
            JSTypedArray::DataPtr(uint8array.internal_op_arrow_const_e867b().op_arrow() as *mut JSTypedArray)
                as *const i8,
            length,
            SeqOneByteString::GetChars(output.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc) as *mut i8,
            alphabet,
        )
    };
    // output_length is the correct length of the output, with padding or
    // without padding, so we do not need to modify the output based on
    // padding here.
    Tagged_Object::new_TaggedImpl_1_usize(output.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeToBase64(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tobase64
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Uint8ArrayPrototypeToBase64(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_Uint8ArrayPrototypeToBase64_method_name: rt::Const<[i8; 30]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.toBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.fromhex
pub unsafe fn Builtin_Impl_Uint8ArrayFromHex(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kUint8ArrayToFromBase64AndHex);
    // 1. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !IsString(input.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kArgumentIsNonString,
                    FactoryBase::<Factory>::internal_input_string_e9aa9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let input_string = String_::Flatten_String__DirectHandle(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(input, SourceLocation::CurrentIfDebug()),
        allocation_type::kYoung,
    );
    // 2. Let result be FromHex(string).
    // 3. If result.[[Error]] is not none, then
    //  a. Throw result.[[Error]].
    // 4. Let resultLength be the length of result.[[Bytes]].
    let mut buffer = DirectHandle::<JSArrayBuffer>::new();
    let input_length = String_::length(input_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
    if input_length % 2 != 0 {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError(Isolate::factory(isolate_3), message_template::kInvalidHexString)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let output_length = input_length / 2;
    let result_buffer =
        MaybeDirectHandle::<JSArrayBuffer>::internal_new_T_271_1b3f5(Factory::NewJSArrayBufferAndBackingStore(
            Isolate::factory(isolate),
            output_length,
            StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
            allocation_type::kYoung,
        ));
    if !result_buffer.internal_ToHandle_T_const_282_87837(&raw mut buffer) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kOutOfMemory,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayFromHex_method_name.p() as *const i8,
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
    }
    let result: bool = {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut input_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut input_content,
            input_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const input_content) {
            let input_vector = String__FlatContent::ToOneByteVector(&raw const input_content);
            ArrayBufferFromHex_const_u8(
                &raw const input_vector,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                JSArrayBuffer::backing_store(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8,
                output_length,
            )
        } else {
            let input_vector = String__FlatContent::ToUC16Vector(&raw const input_content);
            ArrayBufferFromHex_const_u16(
                &raw const input_vector,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                JSArrayBuffer::backing_store(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8,
                output_length,
            )
        }
    };
    if !result {
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError(Isolate::factory(isolate_5), message_template::kInvalidHexString)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 5. Let ta be ? AllocateTypedArray("Uint8Array", %Uint8Array%,
    //  "%Uint8Array.prototype%", resultLength).
    // 6. Set the value at each index of
    //  ta.[[ViewedArrayBuffer]].[[ArrayBufferData]] to the value at the
    //  corresponding index of result.[[Bytes]].
    // 7. Return ta.
    let result_typed_array = DirectHandle::<JSTypedArray>::internal_new_T_674_f08ef(Factory::NewJSTypedArray(
        Isolate::factory(isolate),
        kExternalUint8Array,
        buffer,
        0,
        output_length,
        false,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result_typed_array.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayFromHex(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.fromhex
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Uint8ArrayFromHex(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_Uint8ArrayFromHex_method_name: rt::Const<[i8; 19]> =
    rt::Const::new(rt::chars(b"Uint8Array.fromHex"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfromhex
pub unsafe fn Builtin_Impl_Uint8ArrayPrototypeSetFromHex(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kUint8ArrayToFromBase64AndHex);
    // 1. Let into be the this value.
    // 2. Perform ? ValidateUint8Array(into, write).
    let mut uint8array = DirectHandle::<JSTypedArray>::new();
    let isolate_2 = isolate;
    if !JSTypedArray::Validate(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        Builtin_Impl_Uint8ArrayPrototypeSetFromHex_method_name.p() as *const i8,
        typed_array_access_mode::kWrite,
    )
    .internal_To_T_const_289_0bbc7(&raw mut uint8array)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if !IsUint8JSTypedArray_Tagged_HeapObject(uint8array.internal_op_deref_const_6bcd5().base) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSTypedArray>(
                    Isolate::factory(isolate_3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeSetFromHex_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    uint8array,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if !IsString(input.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate_4),
                    message_template::kArgumentIsNonString,
                    FactoryBase::<Factory>::internal_input_string_e9aa9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let input_string = String_::Flatten_String__DirectHandle(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(input, SourceLocation::CurrentIfDebug()),
        allocation_type::kYoung,
    );
    // 4. Let taRecord be MakeTypedArrayWithBufferWitnessRecord(into, seq-cst).
    // 5. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    // exception.
    // 6. Let byteLength be TypedArrayLength(taRecord).
    let mut out_of_bounds = false;
    let array_length = JSTypedArray::GetLengthOrOutOfBounds(
        uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw mut out_of_bounds,
    );
    if out_of_bounds
        || JSArrayBufferView::WasDetached(
            uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
    {
        let isolate_5 = isolate;
        return Isolate::Throw(
            isolate_5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_5),
                    message_template::kTypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeSetFromHex_method_name.p() as *const i8,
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
    }
    let input_length = String_::length(input_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize;
    if input_length % 2 != 0 {
        let isolate_6 = isolate;
        return Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError(Isolate::factory(isolate_6), message_template::kInvalidHexString)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // If the receiver has length of 0, we should return early
    // with 0 bytes read and 0 bytes write.
    if array_length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewJSUint8ArraySetFromResult(
                Isolate::factory(isolate),
                DirectHandle_Number::internal_new_T_674_84c5b::<Smi>(handle_Smi(Smi::zero(), isolate)),
                DirectHandle_Number::internal_new_T_674_84c5b::<Smi>(handle_Smi(Smi::zero(), isolate)),
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        );
    }
    let mut output_length = input_length / 2;
    output_length = output_length.min(array_length);
    // 7. Let result be FromHex(string, byteLength).
    // 8. Let bytes be result.[[Bytes]].
    // 9. Let written be the length of bytes.
    // 10. NOTE: FromHex does not invoke any user code, so the ArrayBuffer backing
    // into cannot have been detached or shrunk.
    // 11. Assert: written ≤ byteLength.
    // 12. Perform SetUint8ArrayBytes(into, bytes).
    let result: bool =
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut input_content = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut input_content,
                input_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            if String__FlatContent::IsOneByte(&raw const input_content) {
                let input_vector = String__FlatContent::ToOneByteVector(&raw const input_content);
                ArrayBufferFromHex_const_u8(
                    &raw const input_vector,
                    JSArrayBuffer::is_shared(
                        JSArrayBufferView::buffer(uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const JSArrayBufferView)
                        .op_arrow(),
                    ),
                    JSTypedArray::DataPtr(uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8,
                    output_length,
                )
            } else {
                let input_vector = String__FlatContent::ToUC16Vector(&raw const input_content);
                ArrayBufferFromHex_const_u16(
                    &raw const input_vector,
                    JSArrayBuffer::is_shared(
                        JSArrayBufferView::buffer(uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const JSArrayBufferView)
                        .op_arrow(),
                    ),
                    JSTypedArray::DataPtr(uint8array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8,
                    output_length,
                )
            }
        };
    // 13. If result.[[Error]] is not none, then
    //     a. Throw result.[[Error]].
    if !result {
        let isolate_7 = isolate;
        return Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError(Isolate::factory(isolate_7), message_template::kInvalidHexString)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 14. Let resultObject be OrdinaryObjectCreate(%Object.prototype%).
    // 15. Perform ! CreateDataPropertyOrThrow(resultObject, "read",
    // 𝔽(result.[[Read]])).
    // 16. Perform ! CreateDataPropertyOrThrow(resultObject, "written",
    // 𝔽(written)).
    // 17. Return resultObject.
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSUint8ArraySetFromResult(
            Isolate::factory(isolate),
            FactoryBase::<Factory>::NewNumberFromSize_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                output_length.wrapping_mul(2),
            ),
            FactoryBase::<Factory>::NewNumberFromSize_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                output_length,
            ),
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeSetFromHex(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfromhex
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Uint8ArrayPrototypeSetFromHex(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_Uint8ArrayPrototypeSetFromHex_method_name: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.setFromHex"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tohex
pub unsafe fn Builtin_Impl_Uint8ArrayPrototypeToHex(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kUint8ArrayToFromBase64AndHex);
    //  1. Let O be the this value.
    //  2. Perform ? ValidateUint8Array(O).
    if !IsUint8JSTypedArray(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeToHex_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let uint8array = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, Uint8JSTypedArray>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    //  3. Let toEncode be ? GetUint8ArrayBytes(O).
    let mut out_of_bounds = false;
    let length = JSTypedArray::GetLengthOrOutOfBounds(
        uint8array.internal_op_arrow_const_e867b().op_arrow() as *const JSTypedArray,
        &raw mut out_of_bounds,
    );
    if out_of_bounds
        || JSArrayBufferView::WasDetached(
            uint8array.internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_Uint8ArrayPrototypeToHex_method_name.p() as *const i8,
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
    }
    if length > (String_::kMaxLength / 2) as usize {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_4), message_template::kInvalidStringLength)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        );
    }
    //   4. Let out be the empty String.
    let mut output = DirectHandle::<SeqOneByteString>::new();
    let isolate_5 = isolate;
    if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        (length as u32).wrapping_mul(2),
        allocation_type::kYoung,
        AllocationHint::new(),
    )
    .internal_To_T_const_85_50569(&raw mut output)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    //  5. For each byte byte of toEncode, do
    //    a. Let hex be Number::toString(𝔽(byte), 16).
    //    b. Set hex to StringPad(hex, 2, "0", start).
    //    c. Set out to the string-concatenation of out and hex.
    //  6. Return out.
    Uint8ArrayToHex(JSTypedArray::DataPtr(uint8array.internal_op_arrow_const_e867b().op_arrow() as *mut JSTypedArray) as *const i8, length, JSArrayBuffer::is_shared(JSArrayBufferView::buffer(uint8array.internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView).op_arrow()), output)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeToHex(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tohex
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Uint8ArrayPrototypeToHex(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_Uint8ArrayPrototypeToHex_method_name: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.toHex"));
