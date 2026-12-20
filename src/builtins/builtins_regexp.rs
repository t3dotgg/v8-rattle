// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::unique_array::{
    UniqueArray_const_u16, UniqueArray_const_u8, UniqueArray_u16, UniqueArray_u8, UniqueCopyOf_Vector_const_u16,
    UniqueCopyOf_Vector_const_u8,
};
use crate::src::base::vector::ArrayVector_i8_2200;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, DirectHandle_RegExpMatchInfo,
    DirectHandle_String_, HandleScope, Handle_Object, Handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::DoubleToRadixStringView;
use crate::src::objects::casting::{Cast_JSReceiver_JSAny_Handle, Cast_String__Object_Handle, Cast_String__Object_Tagged};
use crate::src::objects::heap_object::{IsJSReceiver, IsString};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, Tagged_String_};
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::char_predicates::{IsAlphaNumeric, IsAscii, IsWhiteSpaceOrLineTerminator};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;

pub unsafe fn Builtin_Impl_RegExpPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSReceiver(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"RegExp.prototype.toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let recv =
        Cast_JSReceiver_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    if recv
        .op_deref()
        .base
        .base
        .op_eq_1_usize(JSFunction::prototype(Isolate::regexp_function(isolate).op_arrow().op_arrow()).base.base)
    {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpPrototypeToString);
    }
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'/');
    let mut source = Handle_Object::new();
    let isolate___2 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSReceiver::new_JSReceiver(recv),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::source_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut source)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut source_str = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !Object::ToString_Object_Handle(isolate, source).To_String__DirectHandle_String__ptr(&raw mut source_str) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, source_str);
    IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'/');
    let mut flags = Handle_Object::new();
    let isolate___4 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSReceiver::new_JSReceiver(recv),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::flags_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut flags)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    let mut flags_str = DirectHandle_String_::new();
    let isolate___5 = isolate;
    if !Object::ToString_Object_Handle(isolate, flags).To_String__DirectHandle_String__ptr(&raw mut flags_str) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, flags_str);
    let mut result__ = DirectHandle_String_::new();
    let isolate___6 = isolate;
    if !IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpPrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture1Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            1,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture1Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture1Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture2Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            2,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture2Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture2Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture3Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            3,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture3Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture3Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture4Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            4,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture4Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture4Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture5Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            5,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture5Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture5Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture6Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            6,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture6Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture6Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture7Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            7,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture7Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture7Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture8Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            8,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture8Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture8Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpCapture9Getter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            9,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture9Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpCapture9Getter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpInputGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    let obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        RegExpMatchInfo::last_input(Isolate::regexp_last_match_info(isolate).op_arrow().op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        (if IsUndefined(obj.op_deref()) {
            Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string())
        } else {
            Cast_String__Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug())
        })
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpInputGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpInputGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpInputSetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut str_ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, value).To_String__DirectHandle_String__ptr(&raw mut str_) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    RegExpMatchInfo::set_last_input(
        Isolate::regexp_last_match_info(isolate).op_arrow().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpInputSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpInputSetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpLastMatchGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticPropertiesWithLastMatch);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate)),
            0,
            std::ptr::null_mut::<bool>(),
        )
        .op_deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLastMatchGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpLastMatchGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpLastParenGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    let match_info = DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate));
    let length = RegExpMatchInfo::number_of_capture_registers(match_info.op_arrow().op_arrow().op_arrow());
    if length <= 2 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    let last_capture: i32 = (length / 2).wrapping_sub(1);
    // We match the SpiderMonkey behavior: return the substring defined by the
    // last pair (after the first pair) of elements of the capture array even if
    // it is empty.
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(isolate, match_info, last_capture, std::ptr::null_mut::<bool>())
            .op_deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLastParenGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpLastParenGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpLeftContextGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticPropertiesWithLastMatch);
    let match_info = DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate));
    let start_index = RegExpMatchInfo::capture(match_info.op_arrow().op_arrow().op_arrow(), 0);
    let last_subject = Handle_String_::new_Tagged_String__Isolate_ptr(
        RegExpMatchInfo::last_subject(match_info.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewSubString_String__Handle(Isolate::factory(isolate), last_subject, 0, start_index as u32)
            .op_deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLeftContextGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpLeftContextGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpRightContextGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticPropertiesWithLastMatch);
    let match_info = DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(Isolate::regexp_last_match_info(isolate));
    let start_index = RegExpMatchInfo::capture(match_info.op_arrow().op_arrow().op_arrow(), 1);
    let last_subject = Handle_String_::new_Tagged_String__Isolate_ptr(
        RegExpMatchInfo::last_subject(match_info.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let len = String_::length(last_subject.op_arrow().op_arrow()) as i32;
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewSubString_String__Handle(Isolate::factory(isolate), last_subject, start_index as u32, len as u32)
            .op_deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpRightContextGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpRightContextGetter(args, isolate).base.ptr()
    }
}

pub const kNoEscape: u8 = 0;

pub const kEscapeToHex: u8 = u8::MAX;

pub static kAsciiEscapes: rt::Const<[u8; 128]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 116, 110, 118, 102, 114, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255,
    255, 255, 36, 255, 255, 255, 40, 41, 42, 43, 255, 255, 46, 47, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255,
    255, 63, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 91, 92, 93, 94, 0, 255,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 123, 124, 125, 255, 0,
]);

pub unsafe fn RegExpEscapeImpl_const_u8(
    isolate: *mut Isolate,
    source: *mut UniqueArray_const_u8,
) -> MaybeDirectHandle_String_ {
    rt::large!(double_to_radix_chars, [i8; 2200]);
    let double_to_radix_buffer = ArrayVector_i8_2200(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    let mut escaped_builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut escaped_builder, isolate);
    let mut start: usize = 0;
    let first_c = *UniqueArray_const_u8::op_index(source, 0);
    if IsAlphaNumeric(first_c as u32) {
        // a. If escaped is the empty String and c is matched by either
        //    DecimalDigit or AsciiLetter, then
        //   i. NOTE: Escaping a leading digit ensures that output corresponds
        //     with pattern text which may be used after a \0 character escape or
        //     a DecimalEscape such as \1 and still match S rather than be
        //     interpreted as an extension of the preceding escape sequence.
        //     Escaping a leading ASCII letter does the same for the context after
        //     \c.
        //   ii. Let numericValue be the numeric value of c.
        //   iii. Let hex be Number::toString(𝔽(numericValue), 16).
        //   iv. Assert: The length of hex is 2.
        //   v. Set escaped to the string-concatenation of the code unit 0x005C
        //      (REVERSE SOLIDUS), "x", and hex.
        start = 1;
        IncrementalStringBuilder::AppendCStringLiteral_3(&raw mut escaped_builder, c"\\x".as_ptr() as *const [i8; 3]);
        let hex = DoubleToRadixStringView(first_c as f64, 16, double_to_radix_buffer);
        IncrementalStringBuilder::AppendString(&raw mut escaped_builder, hex);
    } else {
        start = 0;
    }
    let mut i = start;
    while i < UniqueArray_const_u8::size(source) {
        let cu = *UniqueArray_const_u8::op_index(source, i);
        let cp = cu as u32;
        let mut cmd: u8 = kNoEscape;
        if IsAscii(cu as u32) {
            cmd = *(kAsciiEscapes.p() as *const u8).offset(cu as isize);
        } else {
            // ASCII whitespace and line terminators are hardcoded in the
            // kAsciiEscapes table.
            if IsWhiteSpaceOrLineTerminator(cp) {
                cmd = kEscapeToHex;
            }
        }
        if cmd == kNoEscape {
            // Code point does not need to be escaped.
            if cp == cu as u32 {
                IncrementalStringBuilder::Append_const_u8_const_u8(&raw mut escaped_builder, cp as u8);
            } else {
                IncrementalStringBuilder::Append_const_u8_const_u8(&raw mut escaped_builder, cu);
                IncrementalStringBuilder::Append_const_u8_const_u8(
                    &raw mut escaped_builder,
                    *UniqueArray_const_u8::op_index(source, i),
                );
            }
        } else if cmd == kEscapeToHex {
            // An escape to hex. Output \x or \u depending on how many code units.
            IncrementalStringBuilder::AppendCStringLiteral_3(
                &raw mut escaped_builder,
                if cp <= 0xFF { c"\\x".as_ptr() as *const [i8; 3] } else { c"\\u".as_ptr() as *const [i8; 3] },
            );
            let hex = DoubleToRadixStringView(cp as f64, 16, double_to_radix_buffer);
            IncrementalStringBuilder::AppendString(&raw mut escaped_builder, hex);
        } else {
            // A manual, non-hex escape. See table in kAsciiEscapes.
            IncrementalStringBuilder::AppendCharacter(&raw mut escaped_builder, 92);
            IncrementalStringBuilder::AppendCharacter(&raw mut escaped_builder, cmd);
        }
        i = i.wrapping_add(1);
    }
    IncrementalStringBuilder::Finish(&raw mut escaped_builder, kThrowOnError)
}

pub unsafe fn RegExpEscapeImpl_const_u16(
    isolate: *mut Isolate,
    source: *mut UniqueArray_const_u16,
) -> MaybeDirectHandle_String_ {
    rt::large!(double_to_radix_chars, [i8; 2200]);
    let double_to_radix_buffer = ArrayVector_i8_2200(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    let mut escaped_builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut escaped_builder, isolate);
    IncrementalStringBuilder::ChangeEncoding(&raw mut escaped_builder);
    let mut start: usize = 0;
    let first_c = *UniqueArray_const_u16::op_index(source, 0);
    if IsAlphaNumeric(first_c as u32) {
        // a. If escaped is the empty String and c is matched by either
        //    DecimalDigit or AsciiLetter, then
        //   i. NOTE: Escaping a leading digit ensures that output corresponds
        //     with pattern text which may be used after a \0 character escape or
        //     a DecimalEscape such as \1 and still match S rather than be
        //     interpreted as an extension of the preceding escape sequence.
        //     Escaping a leading ASCII letter does the same for the context after
        //     \c.
        //   ii. Let numericValue be the numeric value of c.
        //   iii. Let hex be Number::toString(𝔽(numericValue), 16).
        //   iv. Assert: The length of hex is 2.
        //   v. Set escaped to the string-concatenation of the code unit 0x005C
        //      (REVERSE SOLIDUS), "x", and hex.
        start = 1;
        IncrementalStringBuilder::AppendCStringLiteral_3(&raw mut escaped_builder, c"\\x".as_ptr() as *const [i8; 3]);
        let hex = DoubleToRadixStringView(first_c as f64, 16, double_to_radix_buffer);
        IncrementalStringBuilder::AppendString(&raw mut escaped_builder, hex);
    } else {
        start = 0;
    }
    let mut i = start;
    while i < UniqueArray_const_u16::size(source) {
        let cu = *UniqueArray_const_u16::op_index(source, i);
        let mut cp = cu as u32;
        let mut cmd: u8 = kNoEscape;
        if IsAscii(cu as u32) {
            cmd = *(kAsciiEscapes.p() as *const u8).offset(cu as isize);
        } else {
            if Utf16::IsLeadSurrogate(cu as i32) {
                if i.wrapping_add(1) < UniqueArray_const_u16::size(source)
                    && Utf16::IsTrailSurrogate(*UniqueArray_const_u16::op_index(source, i.wrapping_add(1)) as i32)
                {
                    // Surrogate pair. Combine them.
                    cp = Utf16::CombineSurrogatePair(
                        cu as u32,
                        *UniqueArray_const_u16::op_index(source, i.wrapping_add(1)) as u32,
                    ) as u32;
                    i = i.wrapping_add(1);
                } else {
                    // Lone lead surrogate.
                    cmd = kEscapeToHex;
                }
            } else if Utf16::IsTrailSurrogate(cu as i32) {
                // Lone trailing surrogate.
                cmd = kEscapeToHex;
            }
            // ASCII whitespace and line terminators are hardcoded in the
            // kAsciiEscapes table.
            if IsWhiteSpaceOrLineTerminator(cp) {
                cmd = kEscapeToHex;
            }
        }
        if cmd == kNoEscape {
            // Code point does not need to be escaped.
            if cp == cu as u32 {
                IncrementalStringBuilder::Append_const_u16_const_u16(&raw mut escaped_builder, cp as u16);
            } else {
                IncrementalStringBuilder::Append_const_u16_const_u16(&raw mut escaped_builder, cu);
                IncrementalStringBuilder::Append_const_u16_const_u16(
                    &raw mut escaped_builder,
                    *UniqueArray_const_u16::op_index(source, i),
                );
            }
        } else if cmd == kEscapeToHex {
            // An escape to hex. Output \x or \u depending on how many code units.
            IncrementalStringBuilder::AppendCStringLiteral_3(
                &raw mut escaped_builder,
                if cp <= 0xFF { c"\\x".as_ptr() as *const [i8; 3] } else { c"\\u".as_ptr() as *const [i8; 3] },
            );
            let hex = DoubleToRadixStringView(cp as f64, 16, double_to_radix_buffer);
            IncrementalStringBuilder::AppendString(&raw mut escaped_builder, hex);
        } else {
            // A manual, non-hex escape. See table in kAsciiEscapes.
            IncrementalStringBuilder::AppendCharacter(&raw mut escaped_builder, 92);
            IncrementalStringBuilder::AppendCharacter(&raw mut escaped_builder, cmd);
        }
        i = i.wrapping_add(1);
    }
    IncrementalStringBuilder::Finish(&raw mut escaped_builder, kThrowOnError)
}

pub unsafe fn Builtin_Impl_RegExpEscape(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpEscape);
    // 1. If S is not a String, throw a TypeError exception.
    if !IsString(value.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_InternalizedString(
                    Isolate::factory(isolate__),
                    message_template::kArgumentIsNonString,
                    FactoryBase_Factory::input_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut str_ = Cast_String__Object_Handle(value, SourceLocation::CurrentIfDebug());
    if String_::length(str_.op_arrow().op_arrow()) == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    let mut escaped = DirectHandle_String_::new();
    // A copy of the input characters is needed because RegExpEscapeImpl builds up
    // the escaped string using IncrementalStringBuilder, which may allocate.
    str_ = String_::Flatten_String__Handle(isolate, str_, allocation_type::kYoung);
    if String_::IsOneByteRepresentationUnderneath(str_.op_deref()) {
        let mut copy = UniqueArray_const_u8::new();
        let _copy = rt::guard(&raw mut copy);
        let no_gc = DisallowGarbageCollection::new();
        {
            let mut t_2 = rt::room!(String__FlatContent);
            rt::temp!(t_1, UniqueArray_u8);
            UniqueCopyOf_Vector_const_u8(
                t_1.p(),
                String__FlatContent::ToOneByteVector({
                    String_::GetFlatContent(&raw mut t_2, str_.op_arrow().op_arrow(), &raw const no_gc);
                    &raw mut t_2
                }),
            );
            UniqueArray_const_u8::op_assign_u8(&raw mut copy, t_1.live())
        };
        let isolate___2 = isolate;
        if {
            rt::temp!(t_3, UniqueArray_const_u8);
            UniqueArray_const_u8::ctor_const_u8(t_3.p(), &raw mut copy);
            !RegExpEscapeImpl_const_u8(isolate, t_3.live()).To_String_(&raw mut escaped)
        } {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    } else {
        let mut copy = UniqueArray_const_u16::new();
        let _copy_2 = rt::guard(&raw mut copy);
        let no_gc = DisallowGarbageCollection::new();
        {
            let mut t_5 = rt::room!(String__FlatContent);
            rt::temp!(t_4, UniqueArray_u16);
            UniqueCopyOf_Vector_const_u16(
                t_4.p(),
                String__FlatContent::ToUC16Vector({
                    String_::GetFlatContent(&raw mut t_5, str_.op_arrow().op_arrow(), &raw const no_gc);
                    &raw mut t_5
                }),
            );
            UniqueArray_const_u16::op_assign_u16(&raw mut copy, t_4.live())
        };
        let isolate___3 = isolate;
        if {
            rt::temp!(t_6, UniqueArray_const_u16);
            UniqueArray_const_u16::ctor_const_u16(t_6.p(), &raw mut copy);
            !RegExpEscapeImpl_const_u16(isolate, t_6.live()).To_String_(&raw mut escaped)
        } {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(escaped.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpEscape(args, isolate).base.ptr()
    }
}
