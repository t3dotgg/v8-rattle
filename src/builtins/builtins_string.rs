// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-string.cc

use crate::include::v8_maybe::Maybe_f64;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::VectorOf_vector_u8_ref;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, DirectHandle_SeqTwoByteString,
    DirectHandle_String_, HandleScope, Handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::DoubleToUint32;
use crate::src::objects::casting::Cast_JSAny_Object_MaybeHandle;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;
use crate::src::utils::memcopy::{CopyChars_u16_u16, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9};

pub unsafe fn IsValidCodePoint(isolate: *mut Isolate, mut value: DirectHandle_Object) -> bool {
    if !IsNumber(value.op_deref())
        && !Object::ToNumber_Object_DirectHandle(isolate, value).ToHandle_Object(&raw mut value)
    {
        return false;
    }
    if Maybe_f64::ToChecked(&Object::IntegerValue_Object_DirectHandle(isolate, value))
        != Object::NumberValue_Tagged_Object(value.op_deref())
    {
        return false;
    }
    if Object::NumberValue_Tagged_Object(value.op_deref()) < 0.0
        || Object::NumberValue_Tagged_Object(value.op_deref()) > 1114111.0
    {
        return false;
    }
    true
}

pub const kInvalidCodePoint: u32 = u32::MAX;

pub unsafe fn NextCodePoint(isolate: *mut Isolate, args: BuiltinArguments, index: i32) -> u32 {
    let mut value =
        DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1i32.wrapping_add(index)));
    if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Object(&raw mut value) {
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
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return kInvalidCodePoint;
    }
    DoubleToUint32(Object::NumberValue_Tagged_Object(value.op_deref()))
}

pub unsafe fn Builtin_Impl_StringFromCodePoint(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let length: i32 = args.length().wrapping_sub(1);
    if length == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    // Optimistically assume that the resulting String contains only one byte
    // characters.
    let mut one_byte_buffer = vector_u8::new();
    let _one_byte_buffer = rt::guard(&raw mut one_byte_buffer);
    vector_u8::reserve(&raw mut one_byte_buffer, length as usize);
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
        vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut one_byte_buffer, &mut (code as u8));
        index = index.wrapping_add(1);
    }
    if index == length {
        let mut result__ = Handle_String_::new();
        let isolate__ = isolate;
        if !FactoryBase_Factory::NewStringFromOneByte(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            VectorOf_vector_u8_ref(&raw mut one_byte_buffer).to_Vector_const_u8_u8(),
            allocation_type::kYoung,
        )
        .To_String_(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base);
    }
    let mut two_byte_buffer = __Cr_vector_u16_afb8d::new();
    let _two_byte_buffer = rt::guard(&raw mut two_byte_buffer);
    __Cr_vector_u16_afb8d::reserve(&raw mut two_byte_buffer, length.wrapping_sub(index) as usize);
    loop {
        if code <= Utf16::kMaxNonSurrogateCharCode {
            __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(&raw mut two_byte_buffer, &mut (code as u16));
        } else {
            __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(
                &raw mut two_byte_buffer,
                &mut Utf16::LeadSurrogate(code),
            );
            __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(
                &raw mut two_byte_buffer,
                &mut Utf16::TrailSurrogate(code),
            );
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
    let mut result = DirectHandle_SeqTwoByteString::new();
    let isolate___2 = isolate;
    if !FactoryBase_Factory::NewRawTwoByteString(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        vector_u8::size(&raw const one_byte_buffer)
            .wrapping_add(__Cr_vector_u16_afb8d::size(&raw const two_byte_buffer)) as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    )
    .To_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let no_gc = DisallowGarbageCollection::new();
    internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
        vector_u8::data(&raw mut one_byte_buffer),
        vector_u8::size(&raw const one_byte_buffer),
    );
    CopyChars_u16_u16(
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc)
            .add(vector_u8::size(&raw const one_byte_buffer)),
        __Cr_vector_u16_afb8d::data(&raw mut two_byte_buffer),
        __Cr_vector_u16_afb8d::size(&raw const two_byte_buffer),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringFromCodePoint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringFromCodePoint(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_StringPrototypeLastIndexOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    String_::LastIndexOf(
        isolate,
        DirectHandle_Object::new_JSAny(BuiltinArguments::receiver(&raw const args)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
    )
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeLastIndexOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringPrototypeLastIndexOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_StringRaw(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let argc = args.length() as u32;
    let raw_string = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        c"raw".as_ptr(),
        allocation_type::kYoung,
    ));
    let mut cooked = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, templ, std::ptr::null::<i8>()).To_JSReceiver(&raw mut cooked) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut raw = DirectHandle_JSAny::new();
    let isolate___2 = isolate;
    if !Cast_JSAny_Object_MaybeHandle(
        Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(cooked),
            DirectHandle_Name::new_String__DirectHandle_String_(raw_string),
        ),
        SourceLocation::CurrentIfDebug(),
    )
    .To_JSAny_DirectHandle_JSAny_ptr(&raw mut raw)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let isolate___3 = isolate;
    if !Object::ToObject_JSAny_DirectHandle(isolate, raw, std::ptr::null::<i8>()).To_JSAny(&raw mut raw) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let mut raw_len = DirectHandle_Object::new();
    let isolate___4 = isolate;
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        raw,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut raw_len)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    let isolate___5 = isolate;
    if !Object::ToLength(isolate, raw_len).To_Object_DirectHandle_Object_ptr(&raw mut raw_len) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    let mut result_builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut result_builder, isolate);
    // Intentional spec violation: we ignore {length} values >= 2^32, because
    // assuming non-empty chunks they would generate too-long strings anyway.
    let raw_len_number = Object::NumberValue_Tagged_Object(raw_len.op_deref());
    let length: u32 = if raw_len_number > u32::MAX as f64 { u32::MAX } else { rt::f64_to_u32(raw_len_number) };
    if length > 0 {
        let mut first_element = DirectHandle_Object::new();
        let isolate___6 = isolate;
        if !Object::GetElement(isolate, raw, 0).To_Object_DirectHandle_Object_ptr(&raw mut first_element) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
            );
        }
        let mut first_string = DirectHandle_String_::new();
        let isolate___7 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, first_element).To_String_(&raw mut first_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
            );
        }
        IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut result_builder, first_string);
        let mut i: u32 = 1;
        let mut arg_i: u32 = 2;
        while i < length {
            if arg_i < argc {
                let mut argument_string = DirectHandle_String_::new();
                let isolate___8 = isolate;
                if !Object::ToString_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, arg_i as i32))
                    .To_String__DirectHandle_String__ptr(&raw mut argument_string)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
                    );
                }
                IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut result_builder, argument_string);
            }
            let mut element = DirectHandle_Object::new();
            let isolate___9 = isolate;
            if !Object::GetElement(isolate, raw, i).To_Object_DirectHandle_Object_ptr(&raw mut element) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___9).exception().base.base.base,
                );
            }
            let mut element_string = DirectHandle_String_::new();
            let isolate___10 = isolate;
            if !Object::ToString_Object_DirectHandle(isolate, element).To_String_(&raw mut element_string) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___10).exception().base.base.base,
                );
            }
            IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut result_builder, element_string);
            i = i.wrapping_add(1);
            arg_i = arg_i.wrapping_add(1);
        }
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___11 = isolate;
    if !IncrementalStringBuilder::Finish(&raw mut result_builder, kThrowOnError).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___11).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringRaw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringRaw(args, isolate).base.ptr()
    }
}
