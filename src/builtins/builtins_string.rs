// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string.cc

use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::{vector_JsType, vector_u16};
use crate::src::base::vector::base_VectorOf_T_256_c0fd9;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::DoubleToUint32;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_bf315;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{CopyChars_u16_u16, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9};

pub unsafe fn IsValidCodePoint(isolate: *mut Isolate, mut value: DirectHandle<Object>) -> bool {
    if !IsNumber(value.internal_op_deref_const_1a7e3())
        && !Object::ToNumber_Object_DirectHandle(isolate, value)
            .internal_ToHandle_T_const_282_02e1b::<Object>(&raw mut value)
    {
        return false;
    }
    if Maybe::<f64>::v8_ToChecked_const_dd023(&Object::IntegerValue_Object_DirectHandle(isolate, value))
        != Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3())
    {
        return false;
    }
    if Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()) < 0.0
        || Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()) > 1114111.0
    {
        return false;
    }
    true
}

pub const kInvalidCodePoint: u32 = u32::MAX;

pub unsafe fn NextCodePoint(isolate: *mut Isolate, args: BuiltinArguments, index: i32) -> u32 {
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1i32.wrapping_add(index)));
    if !Object::ToNumber_Object_DirectHandle(isolate, value).internal_To_T_const_289_76f8d::<Object>(&raw mut value) {
        return kInvalidCodePoint;
    }
    if !IsValidCodePoint(isolate, value) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalidCodePoint,
                    value,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return kInvalidCodePoint;
    }
    DoubleToUint32(Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3()))
}

/// https://tc39.es/ecma262/#sec-string.fromcodepoint
pub unsafe fn Builtin_Impl_StringFromCodePoint(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let length = args.length().wrapping_sub(1);
    if length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    // Optimistically assume that the resulting String contains only one byte
    // characters.
    let mut one_byte_buffer = vector_JsType::new();
    let _one_byte_buffer = rt::guard(&raw mut one_byte_buffer);
    vector_JsType::__Cr_reserve_usize_4df19(&raw mut one_byte_buffer, length as usize);
    let mut code: u32 = 0;
    let mut index: i32 = 0;
    while index < length {
        code = NextCodePoint(isolate, args, index);
        if code == kInvalidCodePoint {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        if code > String_::kMaxOneByteCharCode as u32 {
            break;
        }
        vector_JsType::__Cr_push_back_T_780bf(&raw mut one_byte_buffer, code as u8);
        index = index.wrapping_add(1);
    }
    if index == length {
        let mut result = Handle::<String_>::new();
        let isolate_2 = isolate;
        if !FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            base_VectorOf_T_256_c0fd9::<u8>(&raw mut one_byte_buffer).to_Vector_const_u8_u8(),
            allocation_type::kYoung,
        )
        .internal_To_T_const_80_722a3(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base);
    }
    let mut two_byte_buffer = vector_u16::new();
    let _two_byte_buffer = rt::guard(&raw mut two_byte_buffer);
    vector_u16::__Cr_reserve_usize_4df19(&raw mut two_byte_buffer, length.wrapping_sub(index) as usize);
    loop {
        if code <= Utf16::kMaxNonSurrogateCharCode {
            vector_u16::__Cr_push_back_T_780bf(&raw mut two_byte_buffer, code as u16);
        } else {
            vector_u16::__Cr_push_back_T_780bf(&raw mut two_byte_buffer, Utf16::LeadSurrogate(code));
            vector_u16::__Cr_push_back_T_780bf(&raw mut two_byte_buffer, Utf16::TrailSurrogate(code));
        }
        index = index.wrapping_add(1);
        if index == length {
            break;
        }
        code = NextCodePoint(isolate, args, index);
        if code == kInvalidCodePoint {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    let mut result = DirectHandle::<SeqTwoByteString>::new();
    let isolate_3 = isolate;
    if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        vector_JsType::size(&raw const one_byte_buffer).wrapping_add(vector_u16::size(&raw const two_byte_buffer))
            as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    )
    .internal_To_T_const_85_50569(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
        SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
        vector_JsType::data(&raw mut one_byte_buffer),
        vector_JsType::size(&raw const one_byte_buffer),
    );
    CopyChars_u16_u16(
        SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
            .add(vector_JsType::size(&raw const one_byte_buffer)),
        vector_u16::data(&raw mut two_byte_buffer),
        vector_u16::size(&raw const two_byte_buffer),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringFromCodePoint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-string.fromcodepoint
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringFromCodePoint(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.prototype.lastindexof
pub unsafe fn Builtin_Impl_StringPrototypeLastIndexOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String_::LastIndexOf(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args.receiver()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
        Builtin_Impl_StringPrototypeLastIndexOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.raw
pub unsafe fn Builtin_Impl_StringRaw(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let argc = args.length() as u32;
    let raw_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"raw".as_ptr(),
            allocation_type::kYoung,
        ),
    );
    let mut cooked = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, templ, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut cooked)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut raw = DirectHandle::<JSAny>::new();
    let isolate_3 = isolate;
    if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
        Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(cooked),
            DirectHandle::<Name>::new_T_669::<String_>(raw_string),
        ),
        SourceLocation::CurrentIfDebug(),
    )
    .internal_To_T_const_85_50569(&raw mut raw)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let isolate_4 = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, raw, std::ptr::null::<i8>())
        .internal_To_T_const_289_76f8d::<JSAny>(&raw mut raw)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    let mut raw_len = DirectHandle::<Object>::new();
    let isolate_5 = isolate;
    if !Object::GetProperty_Isolate_ptr(isolate, raw, DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>))).internal_To_T_const_85_50569(&raw mut raw_len) {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base);
    }
    let isolate_6 = isolate;
    if !Object::ToLength(isolate, raw_len).internal_To_T_const_85_50569(&raw mut raw_len) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    rt::local!(result_builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(result_builder, isolate);
    // Intentional spec violation: we ignore {length} values >= 2^32, because
    // assuming non-empty chunks they would generate too-long strings anyway.
    let raw_len_number = Object::NumberValue_Tagged_Object(raw_len.internal_op_deref_const_1a7e3());
    let length: u32 = if raw_len_number > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(raw_len_number) };
    if length > 0 {
        let mut first_element = DirectHandle::<Object>::new();
        let isolate_7 = isolate;
        if !Object::GetElement(isolate, raw, 0).internal_To_T_const_85_50569(&raw mut first_element) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
            );
        }
        let mut first_string = DirectHandle::<String_>::new();
        let isolate_8 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, first_element)
            .internal_To_T_const_289_0bbc7(&raw mut first_string)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
            );
        }
        IncrementalStringBuilder::AppendString_DirectHandle_String_(result_builder, first_string);
        let mut i: u32 = 1;
        let mut arg_i: u32 = 2;
        while i < length {
            if arg_i < argc {
                let mut argument_string = DirectHandle::<String_>::new();
                let isolate_9 = isolate;
                if !Object::ToString_Object_Handle(isolate, args.at::<Object>(arg_i as i32))
                    .internal_To_T_const_85_50569(&raw mut argument_string)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
                    );
                }
                IncrementalStringBuilder::AppendString_DirectHandle_String_(result_builder, argument_string);
            }
            let mut element = DirectHandle::<Object>::new();
            let isolate_10 = isolate;
            if !Object::GetElement(isolate, raw, i).internal_To_T_const_85_50569(&raw mut element) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_10).exception().base.base.base,
                );
            }
            let mut element_string = DirectHandle::<String_>::new();
            let isolate_11 = isolate;
            if !Object::ToString_Object_DirectHandle(isolate, element)
                .internal_To_T_const_289_0bbc7(&raw mut element_string)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_11).exception().base.base.base,
                );
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(result_builder, element_string);
            i = i.wrapping_add(1);
            arg_i = arg_i.wrapping_add(1);
        }
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_12 = isolate;
    if !IncrementalStringBuilder::Finish(result_builder, kThrowOnError).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_12).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringRaw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-string.raw
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringRaw(args, isolate).base.ptr()
    }
}
