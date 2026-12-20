// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-typed-array.cc

use crate::imports::{
    atomic_base64_to_binary_safe, atomic_base64_to_binary_safe_u16, atomic_binary_to_base64, base64_length_from_binary,
    base64_to_binary_safe, base64_to_binary_safe_u16, binary_to_base64, maximal_binary_length_from_base64,
    maximal_binary_length_from_base64_u16,
};
use crate::include::v8_array_buffer::ArrayBufferBase;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, MaybeBase64Options, just, just_move, nothing, nothing_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{UniquePtrI8Array, make_unique_with_n};
use crate::lib::third_party::simdutf::simdutf::{
    BASE64_DEFAULT, BASE64_DEFAULT_NO_PADDING, BASE64_EXTRA_BITS, BASE64_INPUT_REMAINDER, BASE64_URL,
    BASE64_URL_WITH_PADDING, INVALID_BASE64_CHARACTER, LOOSE, OUTPUT_BUFFER_TOO_SMALL, STOP_BEFORE_PARTIAL, STRICT,
    SUCCESS, base64_options, error_code, last_chunk_handling_options, result,
};
use crate::lib::tuple::TupleUsizeStr;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::VectorStrTupleAllocatorUsize;
use crate::opaque::{InitializedFlagTag, SharedFlagTag};
use crate::src::base::atomicops::relaxed_memmove;
use crate::src::base::logging::{cmp_le_impl_usize, unreachable, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationHint, AllocationType, EXTERNAL_UINT8_ARRAY, TypedArrayAccessMode};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, assign_return_failure_on_exception_4, maybe_return,
    throw_new_error_return_failure,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleHeapNumber, Handle, HandleScope, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessorVtable};
use crate::src::objects::elements_kind::is_bigint_typed_array_elements_kind;
use crate::src::objects::heap_object::{is_js_typed_array, is_string};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray, Uint8JSTypedArray};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, is_uint8_js_typed_array, is_uint8_js_typed_array_heap_object};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::get_options_object;
use crate::src::objects::simd::{array_buffer_from_hex_u16, array_buffer_from_hex_u8, uint8_array_to_hex};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, SeqOneByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::compare_chars_equal_i8;

// -----------------------------------------------------------------------------
// ES6 section 22.2 TypedArray Objects

// -----------------------------------------------------------------------------
// ES6 section 22.2 TypedArray Objects

/// ES6 section 22.2.3.1 get %TypedArray%.prototype.buffer
pub unsafe fn builtin_impl_typed_array_prototype_buffer(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_typed_array(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"get %TypedArray%.prototype.buffer".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let typed_array = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSTypedArray>, JSTypedArray, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    TaggedObject::from_tagged_impl(JSTypedArray::get_buffer(typed_array.arrow().arrow(), isolate).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeBuffer(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 22.2 TypedArray Objects

        // ES6 section 22.2.3.1 get %TypedArray%.prototype.buffer
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_buffer(args, isolate).base.ptr()
    }
}

pub unsafe fn cap_relative_index(relative: f64, minimum: isize, maximum: isize) -> isize {
    rt::f64_to_isize(if relative < 0.0 {
        rt::max(relative + maximum as f64, minimum as f64)
    } else {
        rt::min(relative, maximum as f64)
    })
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.copywithin
pub unsafe fn builtin_impl_typed_array_prototype_copy_within(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.copyWithin".as_ptr();
    assign_return_failure_on_exception!(
        &raw mut array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Write
        ),
        isolate
    );
    let len = JSTypedArray::get_length(array.arrow().arrow().arrow()) as isize;
    let mut to: isize = 0;
    let mut from: isize = 0;
    let mut final_ = len;
    if args.length() > 1 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut num,
            Object::integer_value_handle(isolate, args.at::<Object>(1)),
            isolate
        );
        to = cap_relative_index(num, 0, len);
        if args.length() > 2 {
            assign_return_failure_on_exception_4!(
                &raw mut num,
                Object::integer_value_handle(isolate, args.at::<Object>(2)),
                isolate
            );
            from = cap_relative_index(num, 0, len);
            let end = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3));
            if !is_undefined_object(end.deref_object()) {
                assign_return_failure_on_exception_4!(
                    &raw mut num,
                    Object::integer_value_direct_handle(isolate, end),
                    isolate
                );
                final_ = cap_relative_index(num, 0, len);
            }
        }
    }
    let mut count = final_.wrapping_sub(from).min(len.wrapping_sub(to));
    if count <= 0 {
        return TaggedObject::from_tagged_impl(array.deref().base.base);
    }
    // TypedArray buffer may have been transferred/detached during parameter
    // processing above.
    if JSArrayBufferView::was_detached(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
        throw_new_error_return_failure!(isolate, method_name);
    }
    if JSArrayBufferView::is_backed_by_rab(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
        let mut out_of_bounds = false;
        let new_len =
            JSTypedArray::get_length_or_out_of_bounds(array.arrow().arrow().arrow(), &raw mut out_of_bounds) as isize;
        if out_of_bounds {
            let message = MessageTemplate::TypedArrayOOBErrorOperation;
            let operation = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                method_name,
                AllocationType::Young,
            ));
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        message,
                        operation,
                    )
                    .deref()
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
                return TaggedObject::from_tagged_impl(array.deref().base.base);
            }
        }
    }
    // Ensure processed indexes are within array bounds
    let element_size = JSTypedArray::element_size(array.arrow().arrow().arrow());
    // To prevent `to` and `from` making it out of the guard region by changing
    // element size after capping, it suffices to check that the current element
    // size using the original length is still within the max byte length.
    // As, both `to` and `from` were already capped based on the original length.
    let _cmp = cmp_le_impl_usize(element_size.wrapping_mul(len as usize), ArrayBufferBase::MAX_BYTE_LENGTH);
    rt::check!(_cmp, v8_fatal, c"element_size * len <= ArrayBuffer::kMaxByteLength");
    to = to.wrapping_mul(element_size as isize);
    from = from.wrapping_mul(element_size as isize);
    count = count.wrapping_mul(element_size as isize);
    let data = JSTypedArray::data_ptr(array.arrow().arrow().arrow()) as *mut u8;
    if *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(array.arrow().arrow().arrow() as *const JSArrayBufferView).arrow(),
    )) {
        relaxed_memmove(data.offset(to) as *mut i8, data.offset(from) as *const i8, count as usize);
    } else {
        rt::memmove(data.offset(to) as *mut rt::c_void, data.offset(from) as *const rt::c_void, count as usize);
    }
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeCopyWithin(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.copywithin
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_copy_within(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.fill
pub unsafe fn builtin_impl_typed_array_prototype_fill(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    // 2. Let taRecord be ? ValidateTypedArray(O, seq-cst).
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.fill".as_ptr();
    assign_return_failure_on_exception!(
        &raw mut array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Write
        ),
        isolate
    );
    let kind = JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject);
    // 3. Let len be TypedArrayLength(taRecord).
    let len = JSTypedArray::get_length(array.arrow().arrow().arrow()) as isize;
    let mut obj_value = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if is_bigint_typed_array_elements_kind(kind) {
        // 4. If O.[[ContentType]] is bigint, set value to ? ToBigInt(value).
        assign_return_failure_on_exception_3!(
            &raw mut obj_value,
            BigInt::from_object_direct_handle(isolate, obj_value),
            isolate
        );
    } else {
        // 5. Otherwise, set value to ? ToNumber(value).
        assign_return_failure_on_exception_3!(
            &raw mut obj_value,
            Object::to_number_object_direct_handle(isolate, obj_value),
            isolate
        );
    }
    let mut start: isize = 0;
    let mut end = len;
    if args.length() > 2 {
        // 6. Let relativeStart be ? ToIntegerOrInfinity(start).
        let mut num = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
        let mut double_num = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut double_num,
            Object::integer_value_direct_handle(isolate, num),
            isolate
        );
        // 7. If relativeStart = -∞, let startIndex be 0.
        // 8. Else if relativeStart < 0, let startIndex be max(len + relativeStart,
        //    0).
        // 9. Else, let startIndex be min(relativeStart, len).
        start = cap_relative_index(double_num, 0, len);
        // 10. If end is undefined, let relativeEnd be len; else let relativeEnd be
        //     ? ToIntegerOrInfinity(end).
        num = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3));
        if !is_undefined_object(num.deref_object()) {
            // 11. If relativeEnd = -∞, let endIndex be 0.
            // 12. Else if relativeEnd < 0, let endIndex be max(len + relativeEnd, 0).
            // 13. Else, let endIndex be min(relativeEnd, len).
            assign_return_failure_on_exception_4!(
                &raw mut double_num,
                Object::integer_value_direct_handle(isolate, num),
                isolate
            );
            end = cap_relative_index(double_num, 0, len);
        }
    }
    // 14. Set taRecord to MakeTypedArrayWithBufferWitnessRecord(O, seq-cst).
    // 15. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    // exception.
    if JSArrayBufferView::was_detached(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
        throw_new_error_return_failure!(isolate, method_name);
    }
    if JSArrayBufferView::is_variable_length(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
        if JSTypedArray::is_out_of_bounds(array.arrow().arrow().arrow()) {
            let message = MessageTemplate::TypedArrayOOBErrorOperation;
            let operation = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                method_name,
                AllocationType::Young,
            ));
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        message,
                        operation,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        // 16. Set len to TypedArrayLength(taRecord).
        // 17. Set endIndex to min(endIndex, len).
        end = end.min(JSTypedArray::get_length(array.arrow().arrow().arrow()) as isize);
    }
    let count = end.wrapping_sub(start);
    if count <= 0 {
        return TaggedObject::from_tagged_impl(array.deref().base.base);
    }
    // Ensure processed indexes are within array bounds
    // 19. Repeat, while k < endIndex,
    //  a. Let Pk be ! ToString(𝔽(k)).
    //   b. Perform ! Set(O, Pk, value, true).
    //   c. Set k to k + 1.
    // 20. Return O.
    let mut result = DirectHandle::<Object>::new();
    let object = ElementsAccessor::for_kind(kind);
    if !((**(object as *const *const ElementsAccessorVtable)).fill)(
        object,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(array)),
        rt::same_bytes(obj_value),
        start as usize,
        end as usize,
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return result.deref_object();
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.fill
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_fill(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.includes
pub unsafe fn builtin_impl_typed_array_prototype_includes(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.includes".as_ptr();
    assign_return_failure_on_exception!(
        &raw mut array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Read
        ),
        isolate
    );
    if args.length() < 2 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let len = JSTypedArray::get_length(array.arrow().arrow().arrow()) as isize;
    if len == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let mut index: isize = 0;
    if args.length() > 2 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut num,
            Object::integer_value_handle(isolate, args.at::<Object>(2)),
            isolate
        );
        index = cap_relative_index(num, 0, len);
    }
    let search_element = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let elements = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    let result: Maybe<bool> = ((**(elements as *const *const ElementsAccessorVtable)).includes_value)(
        elements,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(array)),
        rt::same_bytes(search_element),
        index as usize,
        len as usize,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::from_just(&raw const result),
        )
        .deref()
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
        builtin_impl_typed_array_prototype_includes(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.indexof
pub unsafe fn builtin_impl_typed_array_prototype_index_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.indexOf".as_ptr();
    assign_return_failure_on_exception!(
        &raw mut array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Read
        ),
        isolate
    );
    let len = JSTypedArray::get_length(array.arrow().arrow().arrow()) as isize;
    if len == 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let mut index: isize = 0;
    if args.length() > 2 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut num,
            Object::integer_value_handle(isolate, args.at::<Object>(2)),
            isolate
        );
        index = cap_relative_index(num, 0, len);
    }
    if JSArrayBufferView::was_detached(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    if JSArrayBufferView::is_variable_length(array.arrow().arrow().arrow() as *const JSArrayBufferView)
        && JSTypedArray::is_out_of_bounds(array.arrow().arrow().arrow())
    {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let search_element = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let elements = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    let result: Maybe<isize> = ((**(elements as *const *const ElementsAccessorVtable)).index_of_value)(
        elements,
        isolate,
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(array)),
        rt::same_bytes(search_element),
        index as usize,
        len as usize,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    FactoryBase::<Factory>::new_number_from_int64::<Isolate, { AllocationType::Young as u8 }>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        Maybe::<isize>::from_just(&raw const result),
    )
    .deref_3()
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
        builtin_impl_typed_array_prototype_index_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.lastindexof
pub unsafe fn builtin_impl_typed_array_prototype_last_index_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.lastIndexOf".as_ptr();
    assign_return_failure_on_exception!(
        &raw mut array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Read
        ),
        isolate
    );
    let len = JSTypedArray::get_length(array.arrow().arrow().arrow()) as isize;
    if len == 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let mut index = len.wrapping_sub(1);
    if args.length() > 2 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut num,
            Object::integer_value_handle(isolate, args.at::<Object>(2)),
            isolate
        );
        // Set a negative value (-1) for returning -1 if num is negative and
        // len + num is still negative. Upper bound is len - 1.
        index = cap_relative_index(num, -1, len).min(len.wrapping_sub(1));
    }
    if index < 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    if JSArrayBufferView::was_detached(array.arrow().arrow().arrow() as *const JSArrayBufferView) {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    if JSArrayBufferView::is_variable_length(array.arrow().arrow().arrow() as *const JSArrayBufferView)
        && JSTypedArray::is_out_of_bounds(array.arrow().arrow().arrow())
    {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let search_element = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let elements = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    let result: Maybe<isize> = ((**(elements as *const *const ElementsAccessorVtable)).last_index_of_value)(
        elements,
        rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(array)),
        rt::same_bytes(search_element),
        index as usize,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    FactoryBase::<Factory>::new_number_from_int64::<Isolate, { AllocationType::Young as u8 }>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        Maybe::<isize>::from_just(&raw const result),
    )
    .deref_3()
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
        builtin_impl_typed_array_prototype_last_index_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.reverse
pub unsafe fn builtin_impl_typed_array_prototype_reverse(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = DirectHandle::<JSTypedArray>::new();
    let method_name: *const i8 = c"%TypedArray%.prototype.reverse".as_ptr();
    assign_return_failure_on_exception!(
        &raw mut array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Write
        ),
        isolate
    );
    let elements = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
    ((**(elements as *const *const ElementsAccessorVtable)).reverse)(
        elements,
        rt::same_bytes(<Tagged<JSObject>>::from_tagged::<JSTypedArray>(array.deref())),
    );
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeReverse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.reverse
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_reverse(args, isolate).base.ptr()
    }
}

pub unsafe fn simdutf_base64_options_vector(ret: *mut VectorStrTupleAllocatorUsize) {
    VectorStrTupleAllocatorUsize::construct_from_initializer_list_initializer_list_4(
        ret,
        initializer_list::<TupleUsizeStr> {
            __begin: &[
                TupleUsizeStr::with_u_i32_move::<7>(rt::literal(b"base64\0"), 6, BASE64_DEFAULT),
                TupleUsizeStr::with_u_i32_move::<10>(rt::literal(b"base64url\0"), 9, BASE64_URL),
            ] as *const [TupleUsizeStr; 2] as *const TupleUsizeStr,
            __size: 2,
        },
    );
}

pub unsafe fn simdutf_last_chunk_handling_options_vector(ret: *mut VectorStrTupleAllocatorUsize) {
    VectorStrTupleAllocatorUsize::construct_from_initializer_list_initializer_list_4(
        ret,
        initializer_list::<TupleUsizeStr> {
            __begin: &[
                TupleUsizeStr::with_u_i32_move::<6>(rt::literal(b"loose\0"), 5, LOOSE),
                TupleUsizeStr::with_u_i32_move::<7>(rt::literal(b"strict\0"), 6, STRICT),
                TupleUsizeStr::with_u_i32_move::<20>(rt::literal(b"stop-before-partial\0"), 19, STOP_BEFORE_PARTIAL),
            ] as *const [TupleUsizeStr; 3] as *const TupleUsizeStr,
            __size: 3,
        },
    );
}

pub unsafe fn map_option_to_enum(
    isolate: *mut Isolate,
    mut option_string: DirectHandle<String>,
    allowed_options: *const VectorStrTupleAllocatorUsize,
) -> Maybe<usize> {
    option_string = String::flatten_isolate_string_direct_handle(isolate, option_string, AllocationType::Young);
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut option_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut option_content, option_string.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const option_content) {
            let option_string_to_compare = FlatContent::to_one_byte_vector(&raw const option_content).data();
            let length = FlatContent::to_one_byte_vector(&raw const option_content).size();
            let mut begin = VectorStrTupleAllocatorUsize::begin_const(allowed_options);
            let end = VectorStrTupleAllocatorUsize::end_const(allowed_options);
            while !eq_wrap_iter_wrap_iter::<TupleUsizeStr>(begin, end) {
                let parts = begin.deref();
                let str_val = &raw const (*parts).__base.base___tuple_leaf.__value;
                let str_size = &raw const (*parts).__base.base___tuple_leaf_.__value;
                let enum_val = &raw const (*parts).__base.base___tuple_leaf__.__value;
                if *str_size == length && compare_chars_equal_i8::<u8>(option_string_to_compare, *str_val, *str_size) {
                    return just::<usize>(*enum_val);
                }
                __wrap_iter::<*const TupleUsizeStr>::inc(&raw mut begin);
            }
        } else {
            let option_string_to_compare = FlatContent::to_uc16_vector(&raw const option_content).data();
            let length = FlatContent::to_uc16_vector(&raw const option_content).size();
            let mut begin = VectorStrTupleAllocatorUsize::begin_const(allowed_options);
            let end = VectorStrTupleAllocatorUsize::end_const(allowed_options);
            while !eq_wrap_iter_wrap_iter::<TupleUsizeStr>(begin, end) {
                let parts = begin.deref();
                let str_val = &raw const (*parts).__base.base___tuple_leaf.__value;
                let str_size = &raw const (*parts).__base.base___tuple_leaf_.__value;
                let enum_val = &raw const (*parts).__base.base___tuple_leaf__.__value;
                if *str_size == length && compare_chars_equal_i8::<u16>(option_string_to_compare, *str_val, *str_size) {
                    return just::<usize>(*enum_val);
                }
                __wrap_iter::<*const TupleUsizeStr>::inc(&raw mut begin);
            }
        }
    }
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                Isolate::factory(isolate),
                MessageTemplate::InvalidOption,
                option_string,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    nothing_2()
}

pub unsafe fn handle_options_bag(isolate: *mut Isolate, options: DirectHandle<Object>) -> MaybeBase64Options {
    let mut alphabet: base64_options = 0;
    let mut last_chunk_handling: last_chunk_handling_options = 0;
    // 1. Let alphabet be ? Get(opts, "alphabet").
    let mut opt_alphabet = DirectHandle::<Object>::new();
    if !JSObject::read_from_options_bag(
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::alphabet_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        isolate,
    )
    .to(&raw mut opt_alphabet)
    {
        return nothing::<pair<usize, usize>>();
    }
    // 2. If alphabet is undefined, set alphabet to "base64".
    if is_undefined_object(opt_alphabet.deref_object()) {
        alphabet = BASE64_DEFAULT;
    } else if !is_string(opt_alphabet.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidOption,
                    opt_alphabet,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return nothing::<pair<usize, usize>>();
    } else {
        // 3. If alphabet is neither "base64" nor "base64url", throw a TypeError
        //    exception.
        let alphabet_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(opt_alphabet);
        if {
            rt::temp!(t, VectorStrTupleAllocatorUsize);
            simdutf_base64_options_vector(t.p());
            !Maybe::<usize>::to(&map_option_to_enum(isolate, alphabet_string, t.live()), &raw mut alphabet)
        } {
            return nothing::<pair<usize, usize>>();
        }
    }
    // 4. Let lastChunkHandling be ? Get(opts, "lastChunkHandling").
    let mut opt_last_chunk_handling = DirectHandle::<Object>::new();
    if !JSObject::read_from_options_bag(
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::last_chunk_handling_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        isolate,
    )
    .to(&raw mut opt_last_chunk_handling)
    {
        return nothing::<pair<usize, usize>>();
    }
    // 5. If lastChunkHandling is undefined, set lastChunkHandling to "loose".
    if is_undefined_object(opt_last_chunk_handling.deref_object()) {
        last_chunk_handling = LOOSE;
    } else if !is_string(opt_last_chunk_handling.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidOption,
                    opt_last_chunk_handling,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return nothing::<pair<usize, usize>>();
    } else {
        // 6. If lastChunkHandling is not one of "loose", "strict", or
        //     "stop-before-partial", throw a type_error exception.
        let last_chunk_handling_string =
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(opt_last_chunk_handling);
        if {
            rt::temp!(t, VectorStrTupleAllocatorUsize);
            simdutf_last_chunk_handling_options_vector(t.p());
            !Maybe::<usize>::to(
                &map_option_to_enum(isolate, last_chunk_handling_string, t.live()),
                &raw mut last_chunk_handling,
            )
        } {
            return nothing::<pair<usize, usize>>();
        }
    }
    just_move::<pair<usize, usize>>(make_pair::<base64_options, last_chunk_handling_options>(
        alphabet,
        last_chunk_handling,
    ))
}

pub unsafe fn to_message_template(error: error_code) -> MessageTemplate {
    match error {
        INVALID_BASE64_CHARACTER => MessageTemplate::InvalidBase64Character,
        BASE64_INPUT_REMAINDER => MessageTemplate::Base64InputRemainder,
        BASE64_EXTRA_BITS => MessageTemplate::Base64ExtraBits,
        _ => unreachable!(),
    }
}

pub unsafe fn array_buffer_from_base64_str(
    input_vector: *const i8,
    input_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    simd_result: *mut result,
    output_length: *mut usize,
) -> UniquePtrI8Array {
    *output_length = maximal_binary_length_from_base64(input_vector, input_length);
    let mut output = make_unique_with_n::<i8>(*output_length);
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

pub unsafe fn array_buffer_from_base64_u16(
    input_vector: *const u16,
    input_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    simd_result: *mut result,
    output_length: *mut usize,
) -> UniquePtrI8Array {
    *output_length = maximal_binary_length_from_base64_u16(input_vector, input_length);
    let mut output = make_unique_with_n::<i8>(*output_length);
    let _output = rt::guard(&raw mut output);
    *simd_result = base64_to_binary_safe_u16(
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

pub unsafe fn array_buffer_set_from_base64_str(
    input_vector: *const i8,
    input_length: usize,
    array_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    typed_array: DirectHandle<JSTypedArray>,
    output_length: *mut usize,
) -> result {
    *output_length = array_length;
    let simd_result: result = if *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView).arrow(),
    )) {
        atomic_base64_to_binary_safe(
            input_vector,
            input_length,
            JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    } else {
        base64_to_binary_safe(
            input_vector,
            input_length,
            JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    };
    simd_result
}

pub unsafe fn array_buffer_set_from_base64_u16(
    input_vector: *const u16,
    input_length: usize,
    array_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    typed_array: DirectHandle<JSTypedArray>,
    output_length: *mut usize,
) -> result {
    *output_length = array_length;
    let simd_result: result = if *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView).arrow(),
    )) {
        atomic_base64_to_binary_safe_u16(
            input_vector,
            input_length,
            JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    } else {
        base64_to_binary_safe_u16(
            input_vector,
            input_length,
            JSTypedArray::data_ptr(typed_array.arrow().arrow().arrow()) as *mut i8,
            output_length,
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    };
    simd_result
}

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.frombase64
pub unsafe fn builtin_impl_uint8_array_from_base64(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(isolate);
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(input),
        AllocationType::Young,
    );
    // 2. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut options = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        &raw mut options,
        get_options_object(isolate, input_options, METHOD_NAME.p() as *const i8),
        isolate
    );
    // Steps 3-8 handled in handle_options_bag
    let mut options_pair = pair::<usize, usize>::new_check_pair_construction_2();
    if !MaybeBase64Options::to_ptr(&handle_options_bag(isolate, options), &raw mut options_pair) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 9. Let result be ? FromBase64(string, alphabet, lastChunkHandling).
    let mut output_length: usize = 0;
    let mut simd_result = result::new();
    let mut buffer = DirectHandle::<JSArrayBuffer>::new();
    rt::scoped!(UniquePtrI8Array, output = UniquePtrI8Array::new());
    let input_length: usize;
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut input_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut input_content, input_string.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const input_content) {
            let input_vector = FlatContent::to_one_byte_vector(&raw const input_content).data();
            input_length = FlatContent::to_one_byte_vector(&raw const input_content).size();
            UniquePtrI8Array::assign_move(
                &raw mut output,
                &mut rt::scoped(array_buffer_from_base64_str(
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
            let input_vector = FlatContent::to_uc16_vector(&raw const input_content).data();
            input_length = FlatContent::to_uc16_vector(&raw const input_content).size();
            UniquePtrI8Array::assign_move(
                &raw mut output,
                &mut rt::scoped(array_buffer_from_base64_u16(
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
        MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(Factory::new_js_array_buffer_and_backing_store(
            Isolate::factory(isolate),
            output_length,
            StrongAlias::<InitializedFlagTag, bool>::from_move(false),
            AllocationType::Young,
        ));
    if !result_buffer.to_handle(&raw mut buffer) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::OutOfMemory,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::memcpy(
        JSArrayBuffer::backing_store(buffer.arrow().arrow().arrow()),
        output.get() as *const rt::c_void,
        output_length,
    );
    // 10. If result.[[Error]] is not none, then
    //    a. Throw result.[[Error]].
    if simd_result.error != SUCCESS {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_syntax_error(Isolate::factory(isolate), to_message_template(simd_result.error))
                    .deref()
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
    let result_typed_array = DirectHandle::<JSTypedArray>::from_handle(Factory::new_js_typed_array(
        Isolate::factory(isolate),
        EXTERNAL_UINT8_ARRAY,
        buffer,
        0,
        output_length,
        false,
    ));
    TaggedObject::from_tagged_impl(result_typed_array.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayFromBase64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.frombase64
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_from_base64(args, isolate).base.ptr()
    }
}

pub static METHOD_NAME: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"Uint8Array.fromBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfrombase64
pub unsafe fn builtin_impl_uint8_array_prototype_set_from_base64(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. Let into be the this value.
    // 2. Perform ? ValidateUint8Array(into, write).
    let mut uint8array = DirectHandle::<JSTypedArray>::new();
    assign_return_failure_on_exception!(
        &raw mut uint8array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p() as *const i8,
            TypedArrayAccessMode::Write
        ),
        isolate
    );
    if !is_uint8_js_typed_array_heap_object(uint8array.deref().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_string::<DirectHandle<JSTypedArray>, JSTypedArray>(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    uint8array,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(isolate);
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(input),
        AllocationType::Young,
    );
    // 4. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut options = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        &raw mut options,
        get_options_object(
            isolate,
            input_options,
            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p() as *const i8
        ),
        isolate
    );
    // Steps 5-10 handled in handle_options_bag
    let mut options_pair = pair::<usize, usize>::new_check_pair_construction_2();
    if !MaybeBase64Options::to_ptr(&handle_options_bag(isolate, options), &raw mut options_pair) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 11. Let taRecord be MakeTypedArrayWithBufferWitnessRecord(into, seq-cst).
    // 12. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    //     exception.
    // 13. Let byteLength be TypedArrayLength(taRecord).
    let mut out_of_bounds = false;
    let array_length =
        JSTypedArray::get_length_or_out_of_bounds(uint8array.arrow().arrow().arrow(), &raw mut out_of_bounds);
    if out_of_bounds || JSArrayBufferView::was_detached(uint8array.arrow().arrow().arrow() as *const JSArrayBufferView)
    {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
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
        return TaggedObject::from_tagged_impl(
            Factory::new_js_uint8_array_set_from_result(
                Isolate::factory(isolate),
                DirectHandleHeapNumber::from_handle_smi(handle::<TaggedSmi, Smi>(Smi::zero(), isolate)),
                DirectHandleHeapNumber::from_handle_smi(handle::<TaggedSmi, Smi>(Smi::zero(), isolate)),
            )
            .deref()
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut input_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut input_content, input_string.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const input_content) {
            let input_vector = FlatContent::to_one_byte_vector(&raw const input_content).data();
            input_length = FlatContent::to_one_byte_vector(&raw const input_content).size();
            simd_result = array_buffer_set_from_base64_str(
                input_vector as *const i8,
                input_length,
                array_length,
                options_pair.first,
                options_pair.second,
                uint8array,
                &raw mut output_length,
            );
        } else {
            let input_vector = FlatContent::to_uc16_vector(&raw const input_content).data();
            input_length = FlatContent::to_uc16_vector(&raw const input_content).size();
            simd_result = array_buffer_set_from_base64_u16(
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
    // already done in array_buffer_set_from_base64.

    // 20. If result.[[Error]] is not none, then
    //    a. Throw result.[[Error]].
    // the typed array length may be less than the required output length. In that
    // case, the result has written in typed array to the available length and
    // we should not throw here.
    if simd_result.error != SUCCESS && simd_result.error != OUTPUT_BUFFER_TOO_SMALL {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_syntax_error(Isolate::factory(isolate), to_message_template(simd_result.error))
                    .deref()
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
    TaggedObject::from_tagged_impl(
        Factory::new_js_uint8_array_set_from_result(
            Isolate::factory(isolate),
            FactoryBase::<Factory>::new_number_from_size(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                simd_result.count,
            ),
            FactoryBase::<Factory>::new_number_from_size(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                output_length,
            ),
        )
        .deref()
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
        builtin_impl_uint8_array_prototype_set_from_base64(args, isolate).base.ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.setFromBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tobase64
pub unsafe fn builtin_impl_uint8_array_prototype_to_base64(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. Let O be the this value.
    // 2. Perform ? ValidateUint8Array(O).
    if !is_uint8_js_typed_array(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let uint8array =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<Uint8JSTypedArray>, Uint8JSTypedArray, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    // 3. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let mut options = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        &raw mut options,
        get_options_object(
            isolate,
            input_options,
            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME.p() as *const i8
        ),
        isolate
    );
    // 4. Let alphabet be ? Get(opts, "alphabet").
    let mut opt_alphabet = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut opt_alphabet,
        JSObject::read_from_options_bag(
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::alphabet_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
            ),
            isolate
        ),
        isolate
    );
    // 5. If alphabet is undefined, set alphabet to "base64".
    let mut alphabet: base64_options = 0;
    if is_undefined_object(opt_alphabet.deref_object()) {
        alphabet = BASE64_DEFAULT;
    } else if !is_string(opt_alphabet.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidOption,
                    opt_alphabet,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    } else {
        // 6. If alphabet is neither "base64" nor "base64url", throw a TypeError
        // exception.
        let alphabet_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(opt_alphabet);
        if {
            rt::temp!(t, VectorStrTupleAllocatorUsize);
            simdutf_base64_options_vector(t.p());
            !Maybe::<usize>::to(&map_option_to_enum(isolate, alphabet_string, t.live()), &raw mut alphabet)
        } {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    // 7. Let omitPadding be ToBoolean(? Get(opts, "omitPadding")).
    let mut omit_padding_object = DirectHandle::<Object>::new();
    let mut omit_padding = false;
    assign_return_failure_on_exception!(
        &raw mut omit_padding_object,
        JSObject::read_from_options_bag(
            options,
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"omitPadding".as_ptr(),
                AllocationType::Young
            )),
            isolate
        ),
        isolate
    );
    if Object::boolean_value::<Isolate>(omit_padding_object.deref_object(), isolate) {
        omit_padding = true;
    }
    let mut out_of_bounds = false;
    let length = JSTypedArray::get_length_or_out_of_bounds(
        uint8array.arrow().arrow() as *const JSTypedArray,
        &raw mut out_of_bounds,
    );
    if out_of_bounds || JSArrayBufferView::was_detached(uint8array.arrow().arrow() as *const JSArrayBufferView) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if alphabet == BASE64_DEFAULT && omit_padding == true {
        alphabet = BASE64_DEFAULT_NO_PADDING;
    } else if alphabet == BASE64_URL && omit_padding == false {
        alphabet = BASE64_URL_WITH_PADDING;
    }
    let output_length = base64_length_from_binary(length, alphabet);
    if output_length > String::MAX_LENGTH as usize {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidStringLength)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if output_length == 0 {
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base
                .base,
        );
    }
    let mut output = DirectHandle::<SeqOneByteString>::new();
    assign_return_failure_on_exception_2!(
        &raw mut output,
        FactoryBase::<Factory>::new_raw_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            output_length as u32,
            AllocationType::Young,
            AllocationHint::new()
        ),
        isolate
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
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

    let simd_result_size: usize = if *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
        JSArrayBufferView::buffer(uint8array.arrow().arrow() as *const JSArrayBufferView).arrow(),
    )) {
        atomic_binary_to_base64(
            JSTypedArray::data_ptr(uint8array.arrow().arrow() as *mut JSTypedArray) as *const i8,
            length,
            SeqOneByteString::get_chars(output.arrow().arrow().arrow(), no_gc) as *mut i8,
            alphabet,
        )
    } else {
        binary_to_base64(
            JSTypedArray::data_ptr(uint8array.arrow().arrow() as *mut JSTypedArray) as *const i8,
            length,
            SeqOneByteString::get_chars(output.arrow().arrow().arrow(), no_gc) as *mut i8,
            alphabet,
        )
    };
    // output_length is the correct length of the output, with padding or
    // without padding, so we do not need to modify the output based on
    // padding here.
    TaggedObject::from_tagged_impl(output.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeToBase64(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tobase64
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_prototype_to_base64(args, isolate).base.ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME: rt::Const<[i8; 30]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.toBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.fromhex
pub unsafe fn builtin_impl_uint8_array_from_hex(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(isolate);
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(input),
        AllocationType::Young,
    );
    // 2. Let result be FromHex(string).
    // 3. If result.[[Error]] is not none, then
    //  a. Throw result.[[Error]].
    // 4. Let resultLength be the length of result.[[Bytes]].
    let mut buffer = DirectHandle::<JSArrayBuffer>::new();
    let input_length = String::length(input_string.arrow().arrow().arrow()) as usize;
    if input_length % 2 != 0 {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_syntax_error(Isolate::factory(isolate), MessageTemplate::InvalidHexString)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let output_length = input_length / 2;
    let result_buffer =
        MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(Factory::new_js_array_buffer_and_backing_store(
            Isolate::factory(isolate),
            output_length,
            StrongAlias::<InitializedFlagTag, bool>::from_move(false),
            AllocationType::Young,
        ));
    if !result_buffer.to_handle(&raw mut buffer) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::OutOfMemory,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_FROM_HEX_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let result: bool = {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut input_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut input_content, input_string.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const input_content) {
            let input_vector = FlatContent::to_one_byte_vector(&raw const input_content);
            array_buffer_from_hex_u8(
                &raw const input_vector,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                JSArrayBuffer::backing_store(buffer.arrow().arrow().arrow()) as *mut u8,
                output_length,
            )
        } else {
            let input_vector = FlatContent::to_uc16_vector(&raw const input_content);
            array_buffer_from_hex_u16(
                &raw const input_vector,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                JSArrayBuffer::backing_store(buffer.arrow().arrow().arrow()) as *mut u8,
                output_length,
            )
        }
    };
    if !result {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_syntax_error(Isolate::factory(isolate), MessageTemplate::InvalidHexString)
                    .deref()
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
    let result_typed_array = DirectHandle::<JSTypedArray>::from_handle(Factory::new_js_typed_array(
        Isolate::factory(isolate),
        EXTERNAL_UINT8_ARRAY,
        buffer,
        0,
        output_length,
        false,
    ));
    TaggedObject::from_tagged_impl(result_typed_array.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayFromHex(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.fromhex
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_from_hex(args, isolate).base.ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_FROM_HEX_METHOD_NAME: rt::Const<[i8; 19]> =
    rt::Const::new(rt::chars(b"Uint8Array.fromHex"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfromhex
pub unsafe fn builtin_impl_uint8_array_prototype_set_from_hex(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. Let into be the this value.
    // 2. Perform ? ValidateUint8Array(into, write).
    let mut uint8array = DirectHandle::<JSTypedArray>::new();
    assign_return_failure_on_exception!(
        &raw mut uint8array,
        JSTypedArray::validate(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(args.receiver()),
            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME.p() as *const i8,
            TypedArrayAccessMode::Write
        ),
        isolate
    );
    if !is_uint8_js_typed_array_heap_object(uint8array.deref().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_string::<DirectHandle<JSTypedArray>, JSTypedArray>(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    uint8array,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 3. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(isolate);
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(input),
        AllocationType::Young,
    );
    // 4. Let taRecord be MakeTypedArrayWithBufferWitnessRecord(into, seq-cst).
    // 5. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    // exception.
    // 6. Let byteLength be TypedArrayLength(taRecord).
    let mut out_of_bounds = false;
    let array_length =
        JSTypedArray::get_length_or_out_of_bounds(uint8array.arrow().arrow().arrow(), &raw mut out_of_bounds);
    if out_of_bounds || JSArrayBufferView::was_detached(uint8array.arrow().arrow().arrow() as *const JSArrayBufferView)
    {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let input_length = String::length(input_string.arrow().arrow().arrow()) as usize;
    if input_length % 2 != 0 {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_syntax_error(Isolate::factory(isolate), MessageTemplate::InvalidHexString)
                    .deref()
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
        return TaggedObject::from_tagged_impl(
            Factory::new_js_uint8_array_set_from_result(
                Isolate::factory(isolate),
                DirectHandleHeapNumber::from_handle_smi(handle::<TaggedSmi, Smi>(Smi::zero(), isolate)),
                DirectHandleHeapNumber::from_handle_smi(handle::<TaggedSmi, Smi>(Smi::zero(), isolate)),
            )
            .deref()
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
    let result: bool = {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut input_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut input_content, input_string.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const input_content) {
            let input_vector = FlatContent::to_one_byte_vector(&raw const input_content);
            array_buffer_from_hex_u8(
                &raw const input_vector,
                JSArrayBuffer::is_shared(
                    JSArrayBufferView::buffer(uint8array.arrow().arrow().arrow() as *const JSArrayBufferView).arrow(),
                ),
                JSTypedArray::data_ptr(uint8array.arrow().arrow().arrow()) as *mut u8,
                output_length,
            )
        } else {
            let input_vector = FlatContent::to_uc16_vector(&raw const input_content);
            array_buffer_from_hex_u16(
                &raw const input_vector,
                JSArrayBuffer::is_shared(
                    JSArrayBufferView::buffer(uint8array.arrow().arrow().arrow() as *const JSArrayBufferView).arrow(),
                ),
                JSTypedArray::data_ptr(uint8array.arrow().arrow().arrow()) as *mut u8,
                output_length,
            )
        }
    };
    // 13. If result.[[Error]] is not none, then
    //     a. Throw result.[[Error]].
    if !result {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_syntax_error(Isolate::factory(isolate), MessageTemplate::InvalidHexString)
                    .deref()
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
    TaggedObject::from_tagged_impl(
        Factory::new_js_uint8_array_set_from_result(
            Isolate::factory(isolate),
            FactoryBase::<Factory>::new_number_from_size(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                output_length.wrapping_mul(2),
            ),
            FactoryBase::<Factory>::new_number_from_size(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                output_length,
            ),
        )
        .deref()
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
        builtin_impl_uint8_array_prototype_set_from_hex(args, isolate).base.ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.setFromHex"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tohex
pub unsafe fn builtin_impl_uint8_array_prototype_to_hex(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    //  1. Let O be the this value.
    //  2. Perform ? ValidateUint8Array(O).
    if !is_uint8_js_typed_array(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_HEX_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let uint8array =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<Uint8JSTypedArray>, Uint8JSTypedArray, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    //  3. Let toEncode be ? GetUint8ArrayBytes(O).
    let mut out_of_bounds = false;
    let length = JSTypedArray::get_length_or_out_of_bounds(
        uint8array.arrow().arrow() as *const JSTypedArray,
        &raw mut out_of_bounds,
    );
    if out_of_bounds || JSArrayBufferView::was_detached(uint8array.arrow().arrow() as *const JSArrayBufferView) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TypedArrayValidateErrorOperation,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_HEX_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if length > (String::MAX_LENGTH / 2) as usize {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidStringLength)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if length == 0 {
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base
                .base,
        );
    }
    //   4. Let out be the empty String.
    let mut output = DirectHandle::<SeqOneByteString>::new();
    assign_return_failure_on_exception_2!(
        &raw mut output,
        FactoryBase::<Factory>::new_raw_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            (length as u32).wrapping_mul(2),
            AllocationType::Young,
            AllocationHint::new()
        ),
        isolate
    );
    //  5. For each byte byte of toEncode, do
    //    a. Let hex be Number::toString(𝔽(byte), 16).
    //    b. Set hex to StringPad(hex, 2, "0", start).
    //    c. Set out to the string-concatenation of out and hex.
    //  6. Return out.
    uint8_array_to_hex(
        JSTypedArray::data_ptr(uint8array.arrow().arrow() as *mut JSTypedArray) as *const i8,
        length,
        JSArrayBuffer::is_shared(
            JSArrayBufferView::buffer(uint8array.arrow().arrow() as *const JSArrayBufferView).arrow(),
        ),
        output,
    )
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeToHex(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tohex
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_prototype_to_hex(args, isolate).base.ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_HEX_METHOD_NAME: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.toHex"));
