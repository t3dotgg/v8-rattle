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
use crate::include::v8_maybe::{Maybe, just, just_copy, nothing};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_unique_with_n};
use crate::lib::third_party::simdutf::simdutf::{
    BASE64_DEFAULT, BASE64_DEFAULT_NO_PADDING, BASE64_EXTRA_BITS, BASE64_INPUT_REMAINDER, BASE64_URL,
    BASE64_URL_WITH_PADDING, INVALID_BASE64_CHARACTER, LOOSE, OUTPUT_BUFFER_TOO_SMALL, STOP_BEFORE_PARTIAL, STRICT,
    SUCCESS, base64_options, error_code, last_chunk_handling_options, result,
};
use crate::lib::tuple::tuple;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::VectorStrTupleUsize;
use crate::src::base::atomicops::relaxed_memmove;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::strong_alias::{InitializedFlag, SharedFlag};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, EXTERNAL_UINT8_ARRAY, TypedArrayAccessMode};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, assign_return_failure_on_exception_5, maybe_return, return_result_or_failure,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::elements::ElementsAccessor;
use crate::src::objects::elements_kind::is_bigint_typed_array_elements_kind;
use crate::src::objects::heap_object::{is_js_typed_array, is_string};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray, Uint8JSTypedArray};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, is_uint8_js_typed_array, is_uint8_js_typed_array_heap_object};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::get_options_object;
use crate::src::objects::simd::{array_buffer_from_hex_u16, array_buffer_from_hex_u8, uint8_array_to_hex};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, SeqOneByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::compare_chars_equal_i8;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{lib::math::isnan_f64, src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 22.2 TypedArray Objects

// -----------------------------------------------------------------------------
// ES6 section 22.2 TypedArray Objects

/// ES6 section 22.2.3.1 get %TypedArray%.prototype.buffer
pub unsafe fn builtin_impl_typed_array_prototype_buffer(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_typed_array(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"get %TypedArray%.prototype.buffer".p(),
                            AllocationType::Young,
                        ),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let typed_array = cast::<JSTypedArray, JSAny, _, Handle_2<JSTypedArray>>(args.receiver());
    TaggedObject::from_tagged_impl(typed_array.get_buffer(isolate).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeBuffer(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // -----------------------------------------------------------------------------
        // ES6 section 22.2 TypedArray Objects

        // ES6 section 22.2.3.1 get %TypedArray%.prototype.buffer
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_buffer(args, isolate).ptr()
    }
}

pub unsafe fn cap_relative_index(relative: f64, minimum: isize, maximum: isize) -> isize {
    rt::dcheck!(!isnan_f64(relative));
    rt::f64_to_isize(if relative < 0.0 {
        rt::max(relative + maximum as f64, minimum as f64)
    } else {
        rt::min(relative, maximum as f64)
    })
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.copywithin
pub unsafe fn builtin_impl_typed_array_prototype_copy_within(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = <DirectHandle<JSTypedArray>>::new();
    let method_name = c"%TypedArray%.prototype.copyWithin".p();
    assign_return_failure_on_exception!(
        isolate,
        array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Write
        )
    );
    let len = array.get_length() as isize;
    let mut to: isize = 0;
    let mut from: isize = 0;
    let mut final_ = len;
    if args.length() > 1 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception!(
            isolate,
            num.p(),
            Object::integer_value_handle(isolate, args.at::<Handle<Object>>(1))
        );
        to = cap_relative_index(num, 0, len);
        if args.length() > 2 {
            assign_return_failure_on_exception!(
                isolate,
                num.p(),
                Object::integer_value_handle(isolate, args.at::<Handle<Object>>(2))
            );
            from = cap_relative_index(num, 0, len);
            let end = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 3));
            if !is_undefined_object(end.deref_object()) {
                assign_return_failure_on_exception!(
                    isolate,
                    num.p(),
                    Object::integer_value_direct_handle(isolate, end)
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
    if array.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayDetachedErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    if array.is_backed_by_rab() {
        let mut out_of_bounds = false;
        let new_len = array.get_length_or_out_of_bounds(out_of_bounds.p()) as isize;
        if out_of_bounds {
            let message = MessageTemplate::TypedArrayOOBErrorOperation;
            let operation = <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
            );
            throw_new_error_return_failure!(isolate, new_type_error_with_args_string_direct_handle(message, operation));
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
    rt::dcheck!(from >= 0);
    rt::dcheck!(from < len);
    rt::dcheck!(to >= 0);
    rt::dcheck!(to < len);
    rt::dcheck!(len.wrapping_sub(count) >= 0);
    let element_size = array.element_size();
    // To prevent `to` and `from` making it out of the guard region by changing
    // element size after capping, it suffices to check that the current element
    // size using the original length is still within the max byte length.
    // As, both `to` and `from` were already capped based on the original length.
    let _cmp = element_size.wrapping_mul(len as usize) <= ArrayBufferBase::MAX_BYTE_LENGTH;
    rt::check!(_cmp, v8_fatal, c"element_size * len <= ArrayBuffer::kMaxByteLength");
    to = to.wrapping_mul(element_size as isize);
    from = from.wrapping_mul(element_size as isize);
    count = count.wrapping_mul(element_size as isize);
    let data = array.data_ptr().cast::<u8>();
    if *array.buffer().is_shared().to_ref() {
        relaxed_memmove(data.offset(to).cast(), data.offset(from).cast(), count as usize);
    } else {
        rt::memmove(data.offset(to).cast::<rt::c_void>(), data.offset(from).cast::<rt::c_void>(), count as usize);
    }
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeCopyWithin(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.copywithin
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_copy_within(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.fill
pub unsafe fn builtin_impl_typed_array_prototype_fill(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let O be the this value.
    // 2. Let taRecord be ? ValidateTypedArray(O, seq-cst).
    let mut array = <DirectHandle<JSTypedArray>>::new();
    let method_name = c"%TypedArray%.prototype.fill".p();
    assign_return_failure_on_exception!(
        isolate,
        array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Write
        )
    );
    let kind = array.get_elements_kind();
    // 3. Let len be TypedArrayLength(taRecord).
    let len = array.get_length() as isize;
    let mut obj_value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if is_bigint_typed_array_elements_kind(kind) {
        // 4. If O.[[ContentType]] is bigint, set value to ? ToBigInt(value).
        if !BigInt::from_object_direct_handle(isolate, obj_value).to_bigint(obj_value.p()) {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else {
        // 5. Otherwise, set value to ? ToNumber(value).
        assign_return_failure_on_exception_3!(
            isolate,
            obj_value.p(),
            Object::to_number_object_direct_handle(isolate, obj_value)
        );
    }
    let mut start: isize = 0;
    let mut end = len;
    if args.length() > 2 {
        // 6. Let relativeStart be ? ToIntegerOrInfinity(start).
        let mut num = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
        let mut double_num = 0.0f64;
        assign_return_failure_on_exception!(isolate, double_num.p(), Object::integer_value_direct_handle(isolate, num));
        // 7. If relativeStart = -∞, let startIndex be 0.
        // 8. Else if relativeStart < 0, let startIndex be max(len + relativeStart,
        //    0).
        // 9. Else, let startIndex be min(relativeStart, len).
        start = cap_relative_index(double_num, 0, len);
        // 10. If end is undefined, let relativeEnd be len; else let relativeEnd be
        //     ? ToIntegerOrInfinity(end).
        num = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 3));
        if !is_undefined_object(num.deref_object()) {
            // 11. If relativeEnd = -∞, let endIndex be 0.
            // 12. Else if relativeEnd < 0, let endIndex be max(len + relativeEnd, 0).
            // 13. Else, let endIndex be min(relativeEnd, len).
            assign_return_failure_on_exception!(
                isolate,
                double_num.p(),
                Object::integer_value_direct_handle(isolate, num)
            );
            end = cap_relative_index(double_num, 0, len);
        }
    }
    // 14. Set taRecord to MakeTypedArrayWithBufferWitnessRecord(O, seq-cst).
    // 15. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    // exception.
    if array.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayDetachedErrorOperation,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    if array.is_variable_length() {
        if array.is_out_of_bounds() {
            let message = MessageTemplate::TypedArrayOOBErrorOperation;
            let operation = <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
            );
            throw_new_error_return_failure!(isolate, new_type_error_with_args_string_direct_handle(message, operation));
        }
        // 16. Set len to TypedArrayLength(taRecord).
        // 17. Set endIndex to min(endIndex, len).
        end = end.min(array.get_length() as isize);
    }
    let count = end.wrapping_sub(start);
    if count <= 0 {
        return TaggedObject::from_tagged_impl(array.deref().base.base);
    }
    // Ensure processed indexes are within array bounds
    rt::dcheck!(start >= 0);
    rt::dcheck!(start < len);
    rt::dcheck!(end >= 0);
    rt::dcheck!(end <= len);
    rt::dcheck!(count <= len);
    // 19. Repeat, while k < endIndex,
    //  a. Let Pk be ! ToString(𝔽(k)).
    //   b. Perform ! Set(O, Pk, value, true).
    //   c. Set k to k + 1.
    // 20. Return O.
    return_result_or_failure!(
        isolate,
        ElementsAccessor::for_kind(kind).fill(
            isolate,
            DirectHandle::from_direct_handle_js_typed_array(array),
            obj_value,
            start as usize,
            end as usize
        )
    );
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeFill(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.fill
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_fill(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.includes
pub unsafe fn builtin_impl_typed_array_prototype_includes(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = <DirectHandle<JSTypedArray>>::new();
    let method_name = c"%TypedArray%.prototype.includes".p();
    assign_return_failure_on_exception!(
        isolate,
        array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Read
        )
    );
    if args.length() < 2 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let len = array.get_length() as isize;
    if len == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let mut index: isize = 0;
    if args.length() > 2 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception!(
            isolate,
            num.p(),
            Object::integer_value_handle(isolate, args.at::<Handle<Object>>(2))
        );
        index = cap_relative_index(num, 0, len);
    }
    let search_element = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let elements = array.get_elements_accessor();
    let result = elements.includes_value(
        isolate,
        DirectHandle::from_direct_handle_js_typed_array(array),
        search_element,
        index as usize,
        len as usize,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeIncludes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.includes
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_includes(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.indexof
pub unsafe fn builtin_impl_typed_array_prototype_index_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = <DirectHandle<JSTypedArray>>::new();
    let method_name = c"%TypedArray%.prototype.indexOf".p();
    assign_return_failure_on_exception!(
        isolate,
        array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Read
        )
    );
    let len = array.get_length() as isize;
    if len == 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let mut index: isize = 0;
    if args.length() > 2 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception!(
            isolate,
            num.p(),
            Object::integer_value_handle(isolate, args.at::<Handle<Object>>(2))
        );
        index = cap_relative_index(num, 0, len);
    }
    if array.was_detached() {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    if array.is_variable_length() && array.is_out_of_bounds() {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let search_element = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let elements = array.get_elements_accessor();
    let result = elements.index_of_value(
        isolate,
        DirectHandle::from_direct_handle_js_typed_array(array),
        search_element,
        index as usize,
        len as usize,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    isolate.factory().new_number_from_int64(result.from_just()).deref().base
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.indexof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_index_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.lastindexof
pub unsafe fn builtin_impl_typed_array_prototype_last_index_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = <DirectHandle<JSTypedArray>>::new();
    let method_name = c"%TypedArray%.prototype.lastIndexOf".p();
    assign_return_failure_on_exception!(
        isolate,
        array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Read
        )
    );
    let len = array.get_length() as isize;
    if len == 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let mut index = len.wrapping_sub(1);
    if args.length() > 2 {
        let mut num = 0.0f64;
        assign_return_failure_on_exception!(
            isolate,
            num.p(),
            Object::integer_value_handle(isolate, args.at::<Handle<Object>>(2))
        );
        // Set a negative value (-1) for returning -1 if num is negative and
        // len + num is still negative. Upper bound is len - 1.
        index = cap_relative_index(num, -1, len).min(len.wrapping_sub(1));
    }
    if index < 0 {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    if array.was_detached() {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    if array.is_variable_length() && array.is_out_of_bounds() {
        return TaggedObject::from_tagged_impl(Smi::from_int(-1).base);
    }
    let search_element = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let elements = array.get_elements_accessor();
    let result = elements.last_index_of_value(
        DirectHandle::from_direct_handle_js_typed_array(array),
        search_element,
        index as usize,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    isolate.factory().new_number_from_int64(result.from_just()).deref().base
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeLastIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.lastindexof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_last_index_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-%typedarray%.prototype.reverse
pub unsafe fn builtin_impl_typed_array_prototype_reverse(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut array = <DirectHandle<JSTypedArray>>::new();
    let method_name = c"%TypedArray%.prototype.reverse".p();
    assign_return_failure_on_exception!(
        isolate,
        array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            method_name,
            TypedArrayAccessMode::Write
        )
    );
    let elements = array.get_elements_accessor();
    elements.reverse(Tagged::from_tagged(array.deref()));
    TaggedObject::from_tagged_impl(array.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TypedArrayPrototypeReverse(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-%typedarray%.prototype.reverse
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_typed_array_prototype_reverse(args, isolate).ptr()
    }
}

pub unsafe fn simdutf_base64_options_vector(ret: Ptr<VectorStrTupleUsize>) {
    *ret.m() = VectorStrTupleUsize::from_initializer_list_initializer_list(initializer_list::of(&[
        tuple::with_3_values_0_i32_move::<7>(Ptr::new(rt::literal(b"base64\0")), 6, BASE64_DEFAULT),
        tuple::with_3_values_0_i32_move::<10>(Ptr::new(rt::literal(b"base64url\0")), 9, BASE64_URL),
    ]));
}

pub unsafe fn simdutf_last_chunk_handling_options_vector(ret: Ptr<VectorStrTupleUsize>) {
    *ret.m() = VectorStrTupleUsize::from_initializer_list_initializer_list(initializer_list::of(&[
        tuple::with_3_values_0_i32_move::<6>(Ptr::new(rt::literal(b"loose\0")), 5, LOOSE),
        tuple::with_3_values_0_i32_move::<7>(Ptr::new(rt::literal(b"strict\0")), 6, STRICT),
        tuple::with_3_values_0_i32_move::<20>(Ptr::new(rt::literal(b"stop-before-partial\0")), 19, STOP_BEFORE_PARTIAL),
    ]));
}

pub unsafe fn map_option_to_enum(
    isolate: Ptr<Isolate>,
    mut option_string: DirectHandle<String>,
    allowed_options: Ptr<VectorStrTupleUsize>,
) -> Maybe<usize> {
    option_string = String::flatten_isolate_string_direct_handle(isolate, option_string, AllocationType::Young);
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut option_content = option_string.get_flat_content(no_gc.p()));
        if option_content.is_one_byte() {
            let option_string_to_compare = option_content.to_one_byte_vector().data();
            let length = option_content.to_one_byte_vector().size();
            let begin = allowed_options.begin();
            let end = allowed_options.end();
            while !eq_wrap_iter(begin, end) {
                let parts = begin.deref();
                let str_val = parts.__base.__value.p();
                let str_size = parts.__base.base___tuple_leaf_.__value.p();
                let enum_val = parts.__base.base___tuple_leaf__.__value.p();
                if *str_size == length && compare_chars_equal_i8(option_string_to_compare, *str_val, *str_size) {
                    return just_copy(*enum_val);
                }
                begin.inc();
            }
        } else {
            let option_string_to_compare = option_content.to_uc16_vector().data();
            let length = option_content.to_uc16_vector().size();
            let begin = allowed_options.begin();
            let end = allowed_options.end();
            while !eq_wrap_iter(begin, end) {
                let parts = begin.deref();
                let str_val = parts.__base.__value.p();
                let str_size = parts.__base.base___tuple_leaf_.__value.p();
                let enum_val = parts.__base.base___tuple_leaf__.__value.p();
                if *str_size == length && compare_chars_equal_i8(option_string_to_compare, *str_val, *str_size) {
                    return just_copy(*enum_val);
                }
                begin.inc();
            }
        }
    }
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_type_error_with_args_string_direct_handle(MessageTemplate::InvalidOption, option_string)
                .deref()
                .base
                .base,
        ),
        Ptr::null(),
        false,
    );
    nothing::<usize>()
}

pub unsafe fn handle_options_bag(
    isolate: Ptr<Isolate>,
    options: DirectHandle<Object, Handle<Object>>,
) -> Maybe<pair<usize, usize>> {
    let mut alphabet: base64_options = 0;
    let mut last_chunk_handling: last_chunk_handling_options = 0;
    // 1. Let alphabet be ? Get(opts, "alphabet").
    let mut opt_alphabet = DirectHandle::<Object, Handle<Object>>::new();
    if !JSObject::read_from_options_bag(
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().alphabet_string()),
        isolate,
    )
    .to_direct_handle_ptr(opt_alphabet.p())
    {
        rt::dcheck!(isolate.has_exception());
        return nothing::<pair<usize, usize>>();
    }
    // 2. If alphabet is undefined, set alphabet to "base64".
    if is_undefined_object(opt_alphabet.deref_object()) {
        alphabet = BASE64_DEFAULT;
    } else if !is_string(opt_alphabet.deref_object()) {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidOption, opt_alphabet)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return nothing::<pair<usize, usize>>();
    } else {
        // 3. If alphabet is neither "base64" nor "base64url", throw a TypeError
        //    exception.
        let alphabet_string = cast::<String, Object, _, DirectHandle<String>>(opt_alphabet);
        if {
            rt::temp!(t, VectorStrTupleUsize);
            simdutf_base64_options_vector(t.p());
            !map_option_to_enum(isolate, alphabet_string, t.live()).to(alphabet.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return nothing::<pair<usize, usize>>();
        }
    }
    // 4. Let lastChunkHandling be ? Get(opts, "lastChunkHandling").
    let mut opt_last_chunk_handling = DirectHandle::<Object, Handle<Object>>::new();
    if !JSObject::read_from_options_bag(
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().last_chunk_handling_string()),
        isolate,
    )
    .to_direct_handle_ptr(opt_last_chunk_handling.p())
    {
        rt::dcheck!(isolate.has_exception());
        return nothing::<pair<usize, usize>>();
    }
    // 5. If lastChunkHandling is undefined, set lastChunkHandling to "loose".
    if is_undefined_object(opt_last_chunk_handling.deref_object()) {
        last_chunk_handling = LOOSE;
    } else if !is_string(opt_last_chunk_handling.deref_object()) {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_object_direct_handle(
                        MessageTemplate::InvalidOption,
                        opt_last_chunk_handling,
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return nothing::<pair<usize, usize>>();
    } else {
        // 6. If lastChunkHandling is not one of "loose", "strict", or
        //     "stop-before-partial", throw a type_error exception.
        let last_chunk_handling_string = cast::<String, Object, _, DirectHandle<String>>(opt_last_chunk_handling);
        if {
            rt::temp!(t, VectorStrTupleUsize);
            simdutf_last_chunk_handling_options_vector(t.p());
            !map_option_to_enum(isolate, last_chunk_handling_string, t.live()).to(last_chunk_handling.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return nothing::<pair<usize, usize>>();
        }
    }
    just(make_pair::<
        Ptr<base64_options>,
        Ptr<last_chunk_handling_options>,
        _,
        _,
        base64_options,
        last_chunk_handling_options,
    >(alphabet, last_chunk_handling))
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
    input_vector: Ptr<i8>,
    input_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    simd_result: Ptr<result>,
    output_length: Ptr<usize>,
) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    *output_length.m() = maximal_binary_length_from_base64(input_vector.raw(), input_length);
    let mut output = make_unique_with_n::<i8>(*output_length);
    let _output = rt::guard(output.p());
    *simd_result.m() = base64_to_binary_safe(
        input_vector.raw(),
        input_length,
        output.get().raw(),
        output_length.raw(),
        alphabet,
        last_chunk_handling,
        /* decode_up_to_bad_char */ true,
    );
    core::mem::forget(_output);
    output
}

pub unsafe fn array_buffer_from_base64_u16(
    input_vector: Ptr<u16>,
    input_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    simd_result: Ptr<result>,
    output_length: Ptr<usize>,
) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    *output_length.m() = maximal_binary_length_from_base64_u16(input_vector.raw(), input_length);
    let mut output = make_unique_with_n::<i8>(*output_length);
    let _output = rt::guard(output.p());
    *simd_result.m() = base64_to_binary_safe_u16(
        input_vector.raw(),
        input_length,
        output.get().raw(),
        output_length.raw(),
        alphabet,
        last_chunk_handling,
        /* decode_up_to_bad_char */ true,
    );
    core::mem::forget(_output);
    output
}

pub unsafe fn array_buffer_set_from_base64_str(
    input_vector: Ptr<i8>,
    input_length: usize,
    array_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    typed_array: DirectHandle<JSTypedArray>,
    output_length: Ptr<usize>,
) -> result {
    *output_length.m() = array_length;
    let simd_result: result = if *typed_array.buffer().is_shared().to_ref() {
        atomic_base64_to_binary_safe(
            input_vector.raw(),
            input_length,
            typed_array.data_ptr().raw() as *mut i8,
            output_length.raw(),
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    } else {
        base64_to_binary_safe(
            input_vector.raw(),
            input_length,
            typed_array.data_ptr().raw() as *mut i8,
            output_length.raw(),
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    };
    simd_result
}

pub unsafe fn array_buffer_set_from_base64_u16(
    input_vector: Ptr<u16>,
    input_length: usize,
    array_length: usize,
    alphabet: base64_options,
    last_chunk_handling: last_chunk_handling_options,
    typed_array: DirectHandle<JSTypedArray>,
    output_length: Ptr<usize>,
) -> result {
    *output_length.m() = array_length;
    let simd_result: result = if *typed_array.buffer().is_shared().to_ref() {
        atomic_base64_to_binary_safe_u16(
            input_vector.raw(),
            input_length,
            typed_array.data_ptr().raw() as *mut i8,
            output_length.raw(),
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    } else {
        base64_to_binary_safe_u16(
            input_vector.raw(),
            input_length,
            typed_array.data_ptr().raw() as *mut i8,
            output_length.raw(),
            alphabet,
            last_chunk_handling,
            /* decode_up_to_bad_char */ true,
        )
    };
    simd_result
}

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.frombase64
pub unsafe fn builtin_impl_uint8_array_from_base64(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ArgumentIsNonString,
                isolate.factory().input_string()
            )
        );
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<String, Object, _, _>(input),
        AllocationType::Young,
    );
    // 2. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut options = DirectHandle::<Object, Handle<Object>>::new();
    if !get_options_object(isolate, input_options, METHOD_NAME.p().cast()).to_js_receiver_object(options.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Steps 3-8 handled in handle_options_bag
    let mut options_pair = pair::<usize, usize>::new_check_pair_construction();
    if !handle_options_bag(isolate, options).to_base64_options(options_pair.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 9. Let result be ? FromBase64(string, alphabet, lastChunkHandling).
    let mut output_length: usize = 0;
    let mut simd_result = result::new();
    let mut buffer = <DirectHandle<JSArrayBuffer>>::new();
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        output = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
    );
    let input_length: usize;
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut input_content = input_string.get_flat_content(no_gc.p()));
        if input_content.is_one_byte() {
            let input_vector = input_content.to_one_byte_vector().data();
            input_length = input_content.to_one_byte_vector().size();
            output.assign_move(Ptr::to(
                &mut rt::scoped(array_buffer_from_base64_str(
                    input_vector.cast(),
                    input_length,
                    options_pair.first,
                    options_pair.second,
                    simd_result.p(),
                    output_length.p(),
                ))
                .0,
            ));
        } else {
            let input_vector = input_content.to_uc16_vector().data();
            input_length = input_content.to_uc16_vector().size();
            output.assign_move(Ptr::to(
                &mut rt::scoped(array_buffer_from_base64_u16(
                    input_vector,
                    input_length,
                    options_pair.first,
                    options_pair.second,
                    simd_result.p(),
                    output_length.p(),
                ))
                .0,
            ));
        }
    }
    let result_buffer = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_js_array_buffer_and_backing_store(
        output_length,
        InitializedFlag::new(false),
        AllocationType::Young,
    ));
    if !result_buffer.to_handle(buffer.p()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::OutOfMemory,
                isolate.factory().new_string_from_ascii_checked(METHOD_NAME.p().cast(), AllocationType::Young)
            )
        );
    }
    rt::memcpy(buffer.backing_store(), output.get().cast::<rt::c_void>(), output_length);
    // 10. If result.[[Error]] is not none, then
    //    a. Throw result.[[Error]].
    if simd_result.error != SUCCESS {
        throw_new_error_return_failure!(isolate, new_syntax_error(to_message_template(simd_result.error)));
    }
    // 11. Let resultLength be the length of result.[[Bytes]].
    // 12. Let ta be ? AllocateTypedArray("Uint8Array", %Uint8Array%,
    //     "%Uint8Array.prototype%", resultLength).
    // 13. Set the value at each index of
    //     ta.[[ViewedArrayBuffer]].[[ArrayBufferData]] to the value at the
    //     corresponding index of result.[[Bytes]].
    // 14. Return ta.
    let result_typed_array = <DirectHandle<JSTypedArray>>::from_handle(isolate.factory().new_js_typed_array(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.frombase64
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_from_base64(args, isolate).ptr()
    }
}

pub static METHOD_NAME: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"Uint8Array.fromBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfrombase64
pub unsafe fn builtin_impl_uint8_array_prototype_set_from_base64(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. Let into be the this value.
    // 2. Perform ? ValidateUint8Array(into, write).
    let mut uint8array = <DirectHandle<JSTypedArray>>::new();
    assign_return_failure_on_exception!(
        isolate,
        uint8array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p().cast(),
            TypedArrayAccessMode::Write
        )
    );
    if !is_uint8_js_typed_array_heap_object(uint8array.deref().base) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_js_typed_array(
                MessageTemplate::IncompatibleMethodReceiver,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p().cast(),
                    AllocationType::Young
                ),
                uint8array
            )
        );
    }
    // 3. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ArgumentIsNonString,
                isolate.factory().input_string()
            )
        );
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<String, Object, _, _>(input),
        AllocationType::Young,
    );
    // 4. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut options = DirectHandle::<Object, Handle<Object>>::new();
    if !get_options_object(
        isolate,
        input_options,
        BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p().cast(),
    )
    .to_js_receiver_object(options.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Steps 5-10 handled in handle_options_bag
    let mut options_pair = pair::<usize, usize>::new_check_pair_construction();
    if !handle_options_bag(isolate, options).to_base64_options(options_pair.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 11. Let taRecord be MakeTypedArrayWithBufferWitnessRecord(into, seq-cst).
    // 12. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    //     exception.
    // 13. Let byteLength be TypedArrayLength(taRecord).
    let mut out_of_bounds = false;
    let array_length = uint8array.get_length_or_out_of_bounds(out_of_bounds.p());
    if out_of_bounds || uint8array.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayValidateErrorOperation,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME.p().cast(),
                    AllocationType::Young
                )
            )
        );
    }
    // If the receiver has length of 0, we should return early
    // with 0 bytes read and 0 bytes write.
    if array_length == 0 {
        return TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_js_uint8_array_set_from_result(
                    DirectHandle::from_handle_smi(handle(Smi::zero(), isolate)),
                    DirectHandle::from_handle_smi(handle(Smi::zero(), isolate)),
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
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut input_content = input_string.get_flat_content(no_gc.p()));
        if input_content.is_one_byte() {
            let input_vector = input_content.to_one_byte_vector().data();
            input_length = input_content.to_one_byte_vector().size();
            simd_result = array_buffer_set_from_base64_str(
                input_vector.cast(),
                input_length,
                array_length,
                options_pair.first,
                options_pair.second,
                uint8array,
                output_length.p(),
            );
        } else {
            let input_vector = input_content.to_uc16_vector().data();
            input_length = input_content.to_uc16_vector().size();
            simd_result = array_buffer_set_from_base64_u16(
                input_vector,
                input_length,
                array_length,
                options_pair.first,
                options_pair.second,
                uint8array,
                output_length.p(),
            );
        }
    }
    // 18. Assert: written ≤ byteLength.
    rt::dcheck!(output_length <= array_length);
    // 19. Perform SetUint8ArrayBytes(into, bytes).
    // already done in array_buffer_set_from_base64.

    // 20. If result.[[Error]] is not none, then
    //    a. Throw result.[[Error]].
    // the typed array length may be less than the required output length. In that
    // case, the result has written in typed array to the available length and
    // we should not throw here.
    if simd_result.error != SUCCESS && simd_result.error != OUTPUT_BUFFER_TOO_SMALL {
        throw_new_error_return_failure!(isolate, new_syntax_error(to_message_template(simd_result.error)));
    }
    // 21. Let resultObject be OrdinaryObjectCreate(%Object.prototype%).
    // 22. Perform ! CreateDataPropertyOrThrow(resultObject, "read",
    //     𝔽(result.[[Read]])).
    // 23. Perform ! CreateDataPropertyOrThrow(resultObject, "written",
    //     𝔽(written)).
    // 24. Return resultObject.
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_uint8_array_set_from_result(
                isolate.factory().new_number_from_size(simd_result.count),
                isolate.factory().new_number_from_size(output_length),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfrombase64
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_prototype_set_from_base64(args, isolate).ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_BASE64_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.setFromBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tobase64
pub unsafe fn builtin_impl_uint8_array_prototype_to_base64(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. Let O be the this value.
    // 2. Perform ? ValidateUint8Array(O).
    if !is_uint8_js_typed_array(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME.p().cast(),
                            AllocationType::Young,
                        ),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let uint8array = cast::<Uint8JSTypedArray, JSAny, _, Handle_2<Uint8JSTypedArray>>(args.receiver());
    // 3. Let opts be ? GetOptionsObject(options).
    let input_options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let mut options = DirectHandle::<Object, Handle<Object>>::new();
    if !get_options_object(isolate, input_options, BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME.p().cast())
        .to_js_receiver_object(options.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // 4. Let alphabet be ? Get(opts, "alphabet").
    let mut opt_alphabet = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        opt_alphabet.p(),
        JSObject::read_from_options_bag(
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().alphabet_string()),
            isolate
        )
    );
    // 5. If alphabet is undefined, set alphabet to "base64".
    let mut alphabet: base64_options = 0;
    if is_undefined_object(opt_alphabet.deref_object()) {
        alphabet = BASE64_DEFAULT;
    } else if !is_string(opt_alphabet.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidOption, opt_alphabet)
        );
    } else {
        // 6. If alphabet is neither "base64" nor "base64url", throw a TypeError
        // exception.
        let alphabet_string = cast::<String, Object, _, DirectHandle<String>>(opt_alphabet);
        if {
            rt::temp!(t, VectorStrTupleUsize);
            simdutf_base64_options_vector(t.p());
            !map_option_to_enum(isolate, alphabet_string, t.live()).to(alphabet.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    // 7. Let omitPadding be ToBoolean(? Get(opts, "omitPadding")).
    let mut omit_padding_object = DirectHandle::<Object, Handle<Object>>::new();
    let mut omit_padding = false;
    assign_return_failure_on_exception_5!(
        isolate,
        omit_padding_object.p(),
        JSObject::read_from_options_bag(
            options,
            DirectHandle::from_handle(
                isolate.factory().new_string_from_ascii_checked(c"omitPadding".p(), AllocationType::Young)
            ),
            isolate
        )
    );
    if Object::boolean_value(omit_padding_object.deref_object(), isolate) {
        omit_padding = true;
    }
    let mut out_of_bounds = false;
    let length = uint8array.get_length_or_out_of_bounds(out_of_bounds.p());
    if out_of_bounds || uint8array.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayValidateErrorOperation,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME.p().cast(),
                    AllocationType::Young
                )
            )
        );
    }
    if alphabet == BASE64_DEFAULT && omit_padding == true {
        alphabet = BASE64_DEFAULT_NO_PADDING;
    } else if alphabet == BASE64_URL && omit_padding == false {
        alphabet = BASE64_URL_WITH_PADDING;
    }
    let output_length = base64_length_from_binary(length, alphabet);
    if output_length > String::MAX_LENGTH as usize {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidStringLength));
    }
    if output_length == 0 {
        return TaggedObject::from_tagged_impl(isolate.factory().empty_string().deref().base.base);
    }
    let mut output = <DirectHandle<SeqOneByteString>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        output.p(),
        isolate.factory().new_raw_one_byte_string(output_length as u32, AllocationType::Young, AllocationHint::new())
    );
    let no_gc = DisallowGarbageCollection::new();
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

    let simd_result_size: usize = if *uint8array.buffer().is_shared().to_ref() {
        atomic_binary_to_base64(
            uint8array.data_ptr().raw() as *const i8,
            length,
            output.get_chars(no_gc).raw() as *mut i8,
            alphabet,
        )
    } else {
        binary_to_base64(
            uint8array.data_ptr().raw() as *const i8,
            length,
            output.get_chars(no_gc).raw() as *mut i8,
            alphabet,
        )
    };
    rt::dcheck!(simd_result_size == output_length);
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tobase64
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_prototype_to_base64(args, isolate).ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_BASE64_METHOD_NAME: rt::Const<[i8; 30]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.toBase64"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.fromhex
pub unsafe fn builtin_impl_uint8_array_from_hex(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ArgumentIsNonString,
                isolate.factory().input_string()
            )
        );
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<String, Object, _, _>(input),
        AllocationType::Young,
    );
    // 2. Let result be FromHex(string).
    // 3. If result.[[Error]] is not none, then
    //  a. Throw result.[[Error]].
    // 4. Let resultLength be the length of result.[[Bytes]].
    let mut buffer = <DirectHandle<JSArrayBuffer>>::new();
    let input_length = input_string.length() as usize;
    if input_length % 2 != 0 {
        throw_new_error_return_failure!(isolate, new_syntax_error(MessageTemplate::InvalidHexString));
    }
    let output_length = input_length / 2;
    let result_buffer = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_js_array_buffer_and_backing_store(
        output_length,
        InitializedFlag::new(false),
        AllocationType::Young,
    ));
    if !result_buffer.to_handle(buffer.p()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::OutOfMemory,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_FROM_HEX_METHOD_NAME.p().cast(),
                    AllocationType::Young
                )
            )
        );
    }
    let result: bool = {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut input_content = input_string.get_flat_content(no_gc.p()));
        if input_content.is_one_byte() {
            let input_vector = input_content.to_one_byte_vector();
            array_buffer_from_hex_u8(
                input_vector.p().raw(),
                SharedFlag::new(false),
                buffer.backing_store().raw() as *mut u8,
                output_length,
            )
        } else {
            let input_vector = input_content.to_uc16_vector();
            array_buffer_from_hex_u16(
                input_vector.p().raw(),
                SharedFlag::new(false),
                buffer.backing_store().raw() as *mut u8,
                output_length,
            )
        }
    };
    if !result {
        throw_new_error_return_failure!(isolate, new_syntax_error(MessageTemplate::InvalidHexString));
    }
    // 5. Let ta be ? AllocateTypedArray("Uint8Array", %Uint8Array%,
    //  "%Uint8Array.prototype%", resultLength).
    // 6. Set the value at each index of
    //  ta.[[ViewedArrayBuffer]].[[ArrayBufferData]] to the value at the
    //  corresponding index of result.[[Bytes]].
    // 7. Return ta.
    let result_typed_array = <DirectHandle<JSTypedArray>>::from_handle(isolate.factory().new_js_typed_array(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.fromhex
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_from_hex(args, isolate).ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_FROM_HEX_METHOD_NAME: rt::Const<[i8; 19]> =
    rt::Const::new(rt::chars(b"Uint8Array.fromHex"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfromhex
pub unsafe fn builtin_impl_uint8_array_prototype_set_from_hex(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    // 1. Let into be the this value.
    // 2. Perform ? ValidateUint8Array(into, write).
    let mut uint8array = <DirectHandle<JSTypedArray>>::new();
    assign_return_failure_on_exception!(
        isolate,
        uint8array.p(),
        JSTypedArray::validate(
            isolate,
            DirectHandle::from_handle_js_any(args.receiver()),
            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME.p().cast(),
            TypedArrayAccessMode::Write
        )
    );
    if !is_uint8_js_typed_array_heap_object(uint8array.deref().base) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_js_typed_array(
                MessageTemplate::IncompatibleMethodReceiver,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME.p().cast(),
                    AllocationType::Young
                ),
                uint8array
            )
        );
    }
    // 3. If string is not a String, throw a TypeError exception.
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if !is_string(input.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ArgumentIsNonString,
                isolate.factory().input_string()
            )
        );
    }
    let input_string = String::flatten_isolate_string_direct_handle(
        isolate,
        cast::<String, Object, _, _>(input),
        AllocationType::Young,
    );
    // 4. Let taRecord be MakeTypedArrayWithBufferWitnessRecord(into, seq-cst).
    // 5. If IsTypedArrayOutOfBounds(taRecord) is true, throw a TypeError
    // exception.
    // 6. Let byteLength be TypedArrayLength(taRecord).
    let mut out_of_bounds = false;
    let array_length = uint8array.get_length_or_out_of_bounds(out_of_bounds.p());
    if out_of_bounds || uint8array.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayValidateErrorOperation,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME.p().cast(),
                    AllocationType::Young
                )
            )
        );
    }
    let input_length = input_string.length() as usize;
    if input_length % 2 != 0 {
        throw_new_error_return_failure!(isolate, new_syntax_error(MessageTemplate::InvalidHexString));
    }
    // If the receiver has length of 0, we should return early
    // with 0 bytes read and 0 bytes write.
    if array_length == 0 {
        return TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_js_uint8_array_set_from_result(
                    DirectHandle::from_handle_smi(handle(Smi::zero(), isolate)),
                    DirectHandle::from_handle_smi(handle(Smi::zero(), isolate)),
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
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut input_content = input_string.get_flat_content(no_gc.p()));
        if input_content.is_one_byte() {
            let input_vector = input_content.to_one_byte_vector();
            array_buffer_from_hex_u8(
                input_vector.p().raw(),
                uint8array.buffer().is_shared(),
                uint8array.data_ptr().raw() as *mut u8,
                output_length,
            )
        } else {
            let input_vector = input_content.to_uc16_vector();
            array_buffer_from_hex_u16(
                input_vector.p().raw(),
                uint8array.buffer().is_shared(),
                uint8array.data_ptr().raw() as *mut u8,
                output_length,
            )
        }
    };
    // 13. If result.[[Error]] is not none, then
    //     a. Throw result.[[Error]].
    if !result {
        throw_new_error_return_failure!(isolate, new_syntax_error(MessageTemplate::InvalidHexString));
    }
    // 14. Let resultObject be OrdinaryObjectCreate(%Object.prototype%).
    // 15. Perform ! CreateDataPropertyOrThrow(resultObject, "read",
    // 𝔽(result.[[Read]])).
    // 16. Perform ! CreateDataPropertyOrThrow(resultObject, "written",
    // 𝔽(written)).
    // 17. Return resultObject.
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_uint8_array_set_from_result(
                isolate.factory().new_number_from_size(output_length.wrapping_mul(2)),
                isolate.factory().new_number_from_size(output_length),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.setfromhex
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_prototype_set_from_hex(args, isolate).ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_SET_FROM_HEX_METHOD_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.setFromHex"));

/// https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tohex
pub unsafe fn builtin_impl_uint8_array_prototype_to_hex(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Uint8ArrayToFromBase64AndHex);
    //  1. Let O be the this value.
    //  2. Perform ? ValidateUint8Array(O).
    if !is_uint8_js_typed_array(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_HEX_METHOD_NAME.p().cast(),
                            AllocationType::Young,
                        ),
                        args.receiver(),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let uint8array = cast::<Uint8JSTypedArray, JSAny, _, Handle_2<Uint8JSTypedArray>>(args.receiver());
    //  3. Let toEncode be ? GetUint8ArrayBytes(O).
    let mut out_of_bounds = false;
    let length = uint8array.get_length_or_out_of_bounds(out_of_bounds.p());
    if out_of_bounds || uint8array.was_detached() {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::TypedArrayValidateErrorOperation,
                isolate.factory().new_string_from_ascii_checked(
                    BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_HEX_METHOD_NAME.p().cast(),
                    AllocationType::Young
                )
            )
        );
    }
    if length > (String::MAX_LENGTH / 2) as usize {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidStringLength));
    }
    if length == 0 {
        return TaggedObject::from_tagged_impl(isolate.factory().empty_string().deref().base.base);
    }
    //   4. Let out be the empty String.
    let mut output = <DirectHandle<SeqOneByteString>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        output.p(),
        isolate.factory().new_raw_one_byte_string(
            (length as u32).wrapping_mul(2),
            AllocationType::Young,
            AllocationHint::new()
        )
    );
    //  5. For each byte byte of toEncode, do
    //    a. Let hex be Number::toString(𝔽(byte), 16).
    //    b. Set hex to StringPad(hex, 2, "0", start).
    //    c. Set out to the string-concatenation of out and hex.
    //  6. Return out.
    uint8_array_to_hex(uint8array.data_ptr().raw() as *const i8, length, uint8array.buffer().is_shared(), output)
}

impl CppBuiltin {
    pub unsafe fn Uint8ArrayPrototypeToHex(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/proposal-arraybuffer-base64/spec/#sec-uint8array.prototype.tohex
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_uint8_array_prototype_to_hex(args, isolate).ptr()
    }
}

pub static BUILTIN_IMPL_UINT8_ARRAY_PROTOTYPE_TO_HEX_METHOD_NAME: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Uint8Array.prototype.toHex"));
