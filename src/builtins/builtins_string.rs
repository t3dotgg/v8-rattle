// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string.cc

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::vector::vector_of;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_4, return_result_or_failure_2,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::numbers::conversions::double_to_uint32;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u8_u16_2};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn is_valid_code_point(isolate: Ptr<Isolate>, mut value: DirectHandle<Object, Handle<Object>>) -> bool {
    if !is_number(value.deref_object())
        && !Object::to_number_object_direct_handle(isolate, value).to_handle_number(value.p())
    {
        return false;
    }
    if Object::integer_value_direct_handle(isolate, value).to_checked()
        != Object::number_value_object(value.deref_object())
    {
        return false;
    }
    if Object::number_value_object(value.deref_object()) < 0.0
        || Object::number_value_object(value.deref_object()) > 1114111.0
    {
        return false;
    }
    true
}

pub const INVALID_CODE_POINT: u32 = u32::MAX;

pub unsafe fn next_code_point(isolate: Ptr<Isolate>, args: BuiltinArguments, index: i32) -> u32 {
    let mut value =
        DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(1i32.wrapping_add(index)));
    if !Object::to_number_object_direct_handle(isolate, value).to_number(value.p()) {
        rt::dcheck!(isolate.has_exception());
        return INVALID_CODE_POINT;
    }
    if !is_valid_code_point(isolate, value) {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_object(MessageTemplate::InvalidCodePoint, value)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return INVALID_CODE_POINT;
    }
    double_to_uint32(Object::number_value_object(value.deref_object()))
}

/// https://tc39.es/ecma262/#sec-string.fromcodepoint
pub unsafe fn builtin_impl_string_from_code_point(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let length = args.length().wrapping_sub(1);
    if length == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    rt::dcheck!(0 < length);
    // Optimistically assume that the resulting String contains only one byte
    // characters.
    rt::scoped!(vector<u8, allocator<u8>>, one_byte_buffer = vector::<u8, allocator<u8>>::new());
    one_byte_buffer.reserve(length as usize);
    let mut code: u32 = 0;
    let mut index: i32 = 0;
    while index < length {
        code = next_code_point(isolate, args, index);
        if code == INVALID_CODE_POINT {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        if code > String::MAX_ONE_BYTE_CHAR_CODE as u32 {
            break;
        }
        one_byte_buffer.push_back_move(code as u8);
        index += 1;
    }
    if index == length {
        let mut result = Handle_2::<String>::new();
        if !isolate
            .factory()
            .new_string_from_one_byte(vector_of(one_byte_buffer.p()).to_vector(), AllocationType::Young)
            .to(result.p())
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        rt::dcheck!(!isolate.has_exception());
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    rt::scoped!(vector<u16, allocator<u16>>, two_byte_buffer = vector::<u16, allocator<u16>>::new());
    two_byte_buffer.reserve(length.wrapping_sub(index) as usize);
    loop {
        if code <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
            two_byte_buffer.push_back_move(code as u16);
        } else {
            two_byte_buffer.push_back_move(Utf16::lead_surrogate(code));
            two_byte_buffer.push_back_move(Utf16::trail_surrogate(code));
        }
        index = index.wrapping_add(1);
        if index == length {
            break;
        }
        code = next_code_point(isolate, args, index);
        if code == INVALID_CODE_POINT {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    let mut result = <DirectHandle<SeqTwoByteString>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        result.p(),
        isolate.factory().new_raw_two_byte_string(
            one_byte_buffer.size().wrapping_add(two_byte_buffer.size()) as u32,
            AllocationType::Young,
            AllocationHint::new()
        )
    );
    let no_gc = DisallowGarbageCollection::new();
    copy_chars_u8_u16_2(result.get_chars(no_gc).raw(), one_byte_buffer.data_mut().raw(), one_byte_buffer.size());
    copy_chars_u16_u16(
        result.get_chars(no_gc).add(one_byte_buffer.size()).raw(),
        two_byte_buffer.data_mut().raw(),
        two_byte_buffer.size(),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringFromCodePoint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-string.fromcodepoint
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_from_code_point(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.prototype.lastindexof
pub unsafe fn builtin_impl_string_prototype_last_index_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String::last_index_of(
        isolate,
        DirectHandle::from_handle_js_any(args.receiver()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeLastIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-string.prototype.lastindexof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_last_index_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.raw
pub unsafe fn builtin_impl_string_raw(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let argc = args.length() as u32;
    let raw_string = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(c"raw".p(), AllocationType::Young),
    );
    let mut cooked = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        cooked.p(),
        Object::to_object_object_direct_handle(isolate, templ, Ptr::null())
    );
    let mut raw = DirectHandle::<JSAny, Handle<JSAny>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        raw.p(),
        cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(cooked),
            DirectHandle::from_direct_handle(raw_string)
        ))
    );
    if !Object::to_object_js_any_direct_handle(isolate, raw, Ptr::null()).to_js_receiver_js_any(raw.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut raw_len = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        raw_len.p(),
        Object::get_property_isolate(
            isolate,
            raw,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string())
        )
    );
    assign_return_failure_on_exception_4!(isolate, raw_len.p(), Object::to_length(isolate, raw_len));
    rt::local!(result_builder = IncrementalStringBuilder::construct(isolate));
    // Intentional spec violation: we ignore {length} values >= 2^32, because
    // assuming non-empty chunks they would generate too-long strings anyway.
    let raw_len_number = Object::number_value_object(raw_len.deref_object());
    let length: u32 = if raw_len_number > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(raw_len_number) };
    if length > 0 {
        let mut first_element = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_failure_on_exception_4!(isolate, first_element.p(), Object::get_element(isolate, raw, 0));
        let mut first_string = <DirectHandle<String>>::new();
        assign_return_failure_on_exception!(
            isolate,
            first_string.p(),
            Object::to_string_object_direct_handle(isolate, first_element)
        );
        result_builder.append_string_string(first_string);
        let mut i: u32 = 1;
        let mut arg_i: u32 = 2;
        while i < length {
            if arg_i < argc {
                let mut argument_string = <DirectHandle<String>>::new();
                assign_return_failure_on_exception_2!(
                    isolate,
                    argument_string.p(),
                    Object::to_string_object_handle(isolate, args.at::<Handle<Object>>(arg_i as i32))
                );
                result_builder.append_string_string(argument_string);
            }
            let mut element = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_failure_on_exception_4!(isolate, element.p(), Object::get_element(isolate, raw, i));
            let mut element_string = <DirectHandle<String>>::new();
            assign_return_failure_on_exception!(
                isolate,
                element_string.p(),
                Object::to_string_object_direct_handle(isolate, element)
            );
            result_builder.append_string_string(element_string);
            i += 1;
            arg_i = arg_i.wrapping_add(1);
        }
    }
    return_result_or_failure_2!(isolate, result_builder.finish(ShouldThrow::ThrowOnError));
}

impl CppBuiltin {
    pub unsafe fn StringRaw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-string.raw
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_raw(args, isolate).ptr()
    }
}
