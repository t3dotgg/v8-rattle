// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string.cc

use crate::include::v8_maybe::Maybe;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::vector::vector_of;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, return_result_or_failure_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::double_to_uint32;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u8_u16_2};

pub unsafe fn is_valid_code_point(isolate: *mut Isolate, mut value: DirectHandle<Object>) -> bool {
    if !is_number(value.deref_object())
        && !Object::to_number_object_direct_handle(isolate, value).to_handle_2::<Object>(&raw mut value)
    {
        return false;
    }
    if Maybe::<f64>::to_checked(&Object::integer_value_direct_handle(isolate, value))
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

pub unsafe fn next_code_point(isolate: *mut Isolate, args: BuiltinArguments, index: i32) -> u32 {
    let mut value = DirectHandle::<Object>::from_handle(args.at::<Object>(1i32.wrapping_add(index)));
    if !Object::to_number_object_direct_handle(isolate, value).to_object(&raw mut value) {
        return INVALID_CODE_POINT;
    }
    if !is_valid_code_point(isolate, value) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::InvalidCodePoint,
                    value,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return INVALID_CODE_POINT;
    }
    double_to_uint32(Object::number_value_object(value.deref_object()))
}

/// https://tc39.es/ecma262/#sec-string.fromcodepoint
pub unsafe fn builtin_impl_string_from_code_point(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let length = args.length().wrapping_sub(1);
    if length == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    // Optimistically assume that the resulting String contains only one byte
    // characters.
    rt::scoped!(vector<u8, allocator<u8>>, one_byte_buffer = vector::<u8, allocator<u8>>::new());
    vector::<u8, allocator<u8>>::reserve_4(&raw mut one_byte_buffer, length as usize);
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
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut one_byte_buffer, code as u8);
        index += 1;
    }
    if index == length {
        let mut result = Handle::<String>::new();
        if !FactoryBase::<Factory>::new_string_from_one_byte(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            vector_of::<vector<u8, allocator<u8>>, u8>(&raw mut one_byte_buffer).to_u8_vector(),
            AllocationType::Young,
        )
        .to(&raw mut result)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    rt::scoped!(vector<u16, allocator<u16>>, two_byte_buffer = vector::<u16, allocator<u16>>::new());
    vector::<u16, allocator<u16>>::reserve(&raw mut two_byte_buffer, length.wrapping_sub(index) as usize);
    loop {
        if code <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
            vector::<u16, allocator<u16>>::push_back_move(&raw mut two_byte_buffer, code as u16);
        } else {
            vector::<u16, allocator<u16>>::push_back_move(&raw mut two_byte_buffer, Utf16::lead_surrogate(code));
            vector::<u16, allocator<u16>>::push_back_move(&raw mut two_byte_buffer, Utf16::trail_surrogate(code));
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
    let mut result = DirectHandle::<SeqTwoByteString>::new();
    assign_return_failure_on_exception_2!(
        &raw mut result,
        FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            vector::<u8, allocator<u8>>::size(&raw const one_byte_buffer)
                .wrapping_add(vector::<u16, allocator<u16>>::size(&raw const two_byte_buffer)) as u32,
            AllocationType::Young,
            AllocationHint::new()
        ),
        isolate
    );
    let no_gc = DisallowGarbageCollection::new();
    copy_chars_u8_u16_2(
        SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
        vector::<u8, allocator<u8>>::data_mut(&raw mut one_byte_buffer),
        vector::<u8, allocator<u8>>::size(&raw const one_byte_buffer),
    );
    copy_chars_u16_u16(
        SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc)
            .add(vector::<u8, allocator<u8>>::size(&raw const one_byte_buffer)),
        vector::<u16, allocator<u16>>::data_mut(&raw mut two_byte_buffer),
        vector::<u16, allocator<u16>>::size(&raw const two_byte_buffer),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringFromCodePoint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-string.fromcodepoint
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_from_code_point(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.prototype.lastindexof
pub unsafe fn builtin_impl_string_prototype_last_index_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String::last_index_of(
        isolate,
        DirectHandle::<Object>::from_handle_js_any(args.receiver()),
        DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2)),
    )
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeLastIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.lastindexof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_last_index_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.raw
pub unsafe fn builtin_impl_string_raw(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let argc = args.length() as u32;
    let raw_string = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        c"raw".as_ptr(),
        AllocationType::Young,
    ));
    let mut cooked = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        &raw mut cooked,
        Object::to_object_object_direct_handle(isolate, templ, std::ptr::null::<i8>()),
        isolate
    );
    let mut raw = DirectHandle::<JSAny>::new();
    assign_return_failure_on_exception_2!(
        &raw mut raw,
        cast::<MaybeHandle<Object>, MaybeHandle<JSAny>, JSAny, Object>(Object::get_property_isolate(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(cooked),
            DirectHandle::<Name>::from_direct_handle(raw_string)
        )),
        isolate
    );
    if !Object::to_object_js_any_direct_handle(isolate, raw, std::ptr::null::<i8>()).to_js_any(&raw mut raw) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut raw_len = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut raw_len,
        Object::get_property_isolate(
            isolate,
            raw,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        ),
        isolate
    );
    assign_return_failure_on_exception_2!(&raw mut raw_len, Object::to_length(isolate, raw_len), isolate);
    rt::local!(result_builder = IncrementalStringBuilder::construct(isolate));
    // Intentional spec violation: we ignore {length} values >= 2^32, because
    // assuming non-empty chunks they would generate too-long strings anyway.
    let raw_len_number = Object::number_value_object(raw_len.deref_object());
    let length: u32 = if raw_len_number > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(raw_len_number) };
    if length > 0 {
        let mut first_element = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(&raw mut first_element, Object::get_element(isolate, raw, 0), isolate);
        let mut first_string = DirectHandle::<String>::new();
        assign_return_failure_on_exception!(
            &raw mut first_string,
            Object::to_string_object_direct_handle(isolate, first_element),
            isolate
        );
        IncrementalStringBuilder::append_string_string(result_builder, first_string);
        let mut i: u32 = 1;
        let mut arg_i: u32 = 2;
        while i < length {
            if arg_i < argc {
                let mut argument_string = DirectHandle::<String>::new();
                assign_return_failure_on_exception_2!(
                    &raw mut argument_string,
                    Object::to_string_object_handle(isolate, args.at::<Object>(arg_i as i32)),
                    isolate
                );
                IncrementalStringBuilder::append_string_string(result_builder, argument_string);
            }
            let mut element = DirectHandle::<Object>::new();
            assign_return_failure_on_exception_2!(&raw mut element, Object::get_element(isolate, raw, i), isolate);
            let mut element_string = DirectHandle::<String>::new();
            assign_return_failure_on_exception!(
                &raw mut element_string,
                Object::to_string_object_direct_handle(isolate, element),
                isolate
            );
            IncrementalStringBuilder::append_string_string(result_builder, element_string);
            i += 1;
            arg_i = arg_i.wrapping_add(1);
        }
    }
    return_result_or_failure_2!(IncrementalStringBuilder::finish(result_builder, ShouldThrow::ThrowOnError), isolate);
}

impl CppBuiltin {
    pub unsafe fn StringRaw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-string.raw
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_raw(args, isolate).base.ptr()
    }
}
