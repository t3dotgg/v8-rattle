// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::vector::base_ArrayVector_T_243_ac2ff;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{DoubleToRadixStringView, kDoubleToRadixMaxChars};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{IsJSReceiver, IsString};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::{InternalizedString, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::char_predicates::{IsAlphaNumeric, IsAscii, IsWhiteSpaceOrLineTerminator};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;

// -----------------------------------------------------------------------------
// ES6 section 21.2 RegExp Objects

// -----------------------------------------------------------------------------
// ES6 section 21.2 RegExp Objects

pub unsafe fn Builtin_Impl_RegExpPrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSReceiver(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"RegExp.prototype.toString".as_ptr(),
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
    let recv = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    if recv.internal_op_deref_const_a21ff().base.base.op_eq::<1>(
        JSFunction::prototype(Isolate::regexp_function(isolate).internal_op_arrow_const_e867b().op_arrow()).base.base,
    ) {
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpPrototypeToString);
    }
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendCharacter(builder, b'/');
    let mut source = Handle::<Object>::new();
    let isolate_3 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(recv), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_source_string_897fb(Isolate::factory(isolate) as *mut FactoryBase<Factory>))).internal_To_T_const_80_722a3(&raw mut source) {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base);
    }
    let mut source_str = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !Object::ToString_Object_Handle(isolate, source).internal_To_T_const_85_50569(&raw mut source_str) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, source_str);
    IncrementalStringBuilder::AppendCharacter(builder, b'/');
    let mut flags = Handle::<Object>::new();
    let isolate_5 = isolate;
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(recv),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_flags_string_815e3(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_80_722a3(&raw mut flags)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    let mut flags_str = DirectHandle::<String_>::new();
    let isolate_6 = isolate;
    if !Object::ToString_Object_Handle(isolate, flags).internal_To_T_const_85_50569(&raw mut flags_str) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, flags_str);
    let mut result = DirectHandle::<String_>::new();
    let isolate_7 = isolate;
    if !IncrementalStringBuilder::Finish(builder, kThrowOnError).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 21.2 RegExp Objects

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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            1,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            2,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            3,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            4,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            5,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            6,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            7,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            8,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            9,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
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

// The properties `input` and `$_` are aliases for each other.  When this
// value is set, the value it is set to is coerced to a string.
// Getter and setter for the input.

// The properties `input` and `$_` are aliases for each other.  When this
// value is set, the value it is set to is coerced to a string.
// Getter and setter for the input.

pub unsafe fn Builtin_Impl_RegExpInputGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    let obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        RegExpMatchInfo::last_input(
            Isolate::regexp_last_match_info(isolate).internal_op_arrow_const_e867b().op_arrow(),
        ),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        (if IsUndefined(obj.internal_op_deref_const_1a7e3()) {
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
            )
        } else {
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                obj.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
        })
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpInputGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // The properties `input` and `$_` are aliases for each other.  When this
        // value is set, the value it is set to is coerced to a string.
        // Getter and setter for the input.

        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpInputGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpInputSetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.atOrUndefined(isolate, 1);
    let mut str_ = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, value).internal_To_T_const_85_50569(&raw mut str_) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    RegExpMatchInfo::set_last_input(
        Isolate::regexp_last_match_info(isolate).internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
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

/// Getters for the static properties lastMatch, lastParen, leftContext, and
/// rightContext of the RegExp constructor.  The properties are computed based
/// on the captures array of the last successful match and the subject string
/// of the last successful match.
pub unsafe fn Builtin_Impl_RegExpLastMatchGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticPropertiesWithLastMatch);
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(
            isolate,
            DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate)),
            0,
            std::ptr::null_mut::<bool>(),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLastMatchGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Getters for the static properties lastMatch, lastParen, leftContext, and
        // rightContext of the RegExp constructor.  The properties are computed based
        // on the captures array of the last successful match and the subject string
        // of the last successful match.
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpLastMatchGetter(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RegExpLastParenGetter(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpStaticProperties);
    let match_info =
        DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate));
    let length =
        RegExpMatchInfo::number_of_capture_registers(match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if length <= 2 {
        // No captures.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    let last_capture = (length / 2).wrapping_sub(1);
    // We match the SpiderMonkey behavior: return the substring defined by the
    // last pair (after the first pair) of elements of the capture array even if
    // it is empty.
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::GenericCaptureGetter(isolate, match_info, last_capture, std::ptr::null_mut::<bool>())
            .internal_op_deref_const_a21ff()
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
    let match_info =
        DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate));
    let start_index = RegExpMatchInfo::capture(match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
    let last_subject = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
        RegExpMatchInfo::last_subject(match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewSubString_String__Handle(Isolate::factory(isolate), last_subject, 0, start_index as u32)
            .internal_op_deref_const_a21ff()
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
    let match_info =
        DirectHandle::<RegExpMatchInfo>::internal_new_T_674_f08ef(Isolate::regexp_last_match_info(isolate));
    let start_index = RegExpMatchInfo::capture(match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 1);
    let last_subject = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
        RegExpMatchInfo::last_subject(match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let len = String_::length(last_subject.internal_op_arrow_const_e867b().op_arrow()) as i32;
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewSubString_String__Handle(Isolate::factory(isolate), last_subject, start_index as u32, len as u32)
            .internal_op_deref_const_a21ff()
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
    source: *mut UniqueArray<u8, *const u8>,
) -> MaybeDirectHandle<String_> {
    rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
    let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    rt::local!(escaped_builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(escaped_builder, isolate);
    // 3. Let cpList be StringToCodePoints(S).
    // 4. For each code point c of cpList, do
    // (Done below.)

    let first_c = *UniqueArray::<u8, *const u8>::base_op_index_usize_const_40485(source, 0);
    let start: usize;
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
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(escaped_builder, c"\\x".as_ptr() as *const [i8; 3]);
        let hex = DoubleToRadixStringView(first_c as f64, 16, double_to_radix_buffer);
        IncrementalStringBuilder::AppendString(escaped_builder, hex);
    } else {
        start = 0;
    }
    // EncodeForRegExpEscape
    //
    // 1. If c is matched by SyntaxCharacter or c is U+002F (SOLIDUS), then a.
    //    Return the string-concatenation of 0x005C (REVERSE SOLIDUS) and
    //    UTF16EncodeCodePoint(c).
    // 2. Else if c is the code point listed in some cell of the “Code Point”
    //    column of Table 63, then a. Return the string-concatenation of 0x005C
    //    (REVERSE SOLIDUS) and the string in the “ControlEscape” column of the
    //    row whose “Code Point” column contains c.
    // 3. Let otherPunctuators be the string-concatenation of ",-=<>#&!%:;@~'`"
    //    and the code unit 0x0022 (QUOTATION MARK).
    // 4. Let toEscape be StringToCodePoints(otherPunctuators).
    // 5. If toEscape contains c, c is matched by either WhiteSpace or
    //    LineTerminator, or c has the same numeric value as a leading surrogate
    //    or trailing surrogate, then a. Let cNum be the numeric value of c. b. If
    //    cNum ≤ 0xFF, then i. Let hex be Number::toString(𝔽(cNum), 16). ii.
    //    Return the string-concatenation of the code unit 0x005C (REVERSE
    //    SOLIDUS), "x", and StringPad(hex, 2, "0", start). c. Let escaped be the
    //    empty String. d. Let codeUnits be UTF16EncodeCodePoint(c). e. For each
    //    code unit cu of codeUnits, do i. Set escaped to the string-concatenation
    //    of escaped and UnicodeEscape(cu). f. Return escaped.
    // 6. Return UTF16EncodeCodePoint(c).
    //
    // Steps 1-2 above are done by table lookup in kAsciiEscapes. For step 3,
    // matching otherPuncatuators, quotation mark, and ASCII whitespace is done by
    // table lookup in kAsciiEscapes. Non-ASCII whitespace and line terminators in
    // step 5 are matched manually below.

    let mut i = start;
    while i < UniqueArray::<u8, *const u8>::size(source) {
        let cu = *UniqueArray::<u8, *const u8>::base_op_index_usize_const_40485(source, i);
        let cp = cu as u32;
        let mut cmd = kNoEscape;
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
                IncrementalStringBuilder::Append_u8::<u8>(escaped_builder, cp as u8);
            } else {
                IncrementalStringBuilder::Append_u8::<u8>(escaped_builder, cu);
                IncrementalStringBuilder::Append_u8::<u8>(
                    escaped_builder,
                    *UniqueArray::<u8, *const u8>::base_op_index_usize_const_40485(source, i),
                );
            }
        } else if cmd == kEscapeToHex {
            // An escape to hex. Output \x or \u depending on how many code units.
            IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(
                escaped_builder,
                if cp <= 0xFF { c"\\x".as_ptr() as *const [i8; 3] } else { c"\\u".as_ptr() as *const [i8; 3] },
            );
            let hex = DoubleToRadixStringView(cp as f64, 16, double_to_radix_buffer);
            IncrementalStringBuilder::AppendString(escaped_builder, hex);
        } else {
            // A manual, non-hex escape. See table in kAsciiEscapes.
            IncrementalStringBuilder::AppendCharacter(escaped_builder, 92);
            IncrementalStringBuilder::AppendCharacter(escaped_builder, cmd);
        }
        i = i.wrapping_add(1);
    }
    IncrementalStringBuilder::Finish(escaped_builder, kThrowOnError)
}

pub unsafe fn RegExpEscapeImpl_const_u16(
    isolate: *mut Isolate,
    source: *mut UniqueArray<u16, *const u16>,
) -> MaybeDirectHandle<String_> {
    rt::local!(double_to_radix_chars, [i8; kDoubleToRadixMaxChars as usize]);
    let double_to_radix_buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    rt::local!(escaped_builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(escaped_builder, isolate);
    IncrementalStringBuilder::ChangeEncoding(escaped_builder);
    // 3. Let cpList be StringToCodePoints(S).
    // 4. For each code point c of cpList, do
    // (Done below.)

    let first_c = *UniqueArray::<u16, *const u16>::base_op_index_usize_const_40485(source, 0);
    let start: usize;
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
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(escaped_builder, c"\\x".as_ptr() as *const [i8; 3]);
        let hex = DoubleToRadixStringView(first_c as f64, 16, double_to_radix_buffer);
        IncrementalStringBuilder::AppendString(escaped_builder, hex);
    } else {
        start = 0;
    }
    // EncodeForRegExpEscape
    //
    // 1. If c is matched by SyntaxCharacter or c is U+002F (SOLIDUS), then a.
    //    Return the string-concatenation of 0x005C (REVERSE SOLIDUS) and
    //    UTF16EncodeCodePoint(c).
    // 2. Else if c is the code point listed in some cell of the “Code Point”
    //    column of Table 63, then a. Return the string-concatenation of 0x005C
    //    (REVERSE SOLIDUS) and the string in the “ControlEscape” column of the
    //    row whose “Code Point” column contains c.
    // 3. Let otherPunctuators be the string-concatenation of ",-=<>#&!%:;@~'`"
    //    and the code unit 0x0022 (QUOTATION MARK).
    // 4. Let toEscape be StringToCodePoints(otherPunctuators).
    // 5. If toEscape contains c, c is matched by either WhiteSpace or
    //    LineTerminator, or c has the same numeric value as a leading surrogate
    //    or trailing surrogate, then a. Let cNum be the numeric value of c. b. If
    //    cNum ≤ 0xFF, then i. Let hex be Number::toString(𝔽(cNum), 16). ii.
    //    Return the string-concatenation of the code unit 0x005C (REVERSE
    //    SOLIDUS), "x", and StringPad(hex, 2, "0", start). c. Let escaped be the
    //    empty String. d. Let codeUnits be UTF16EncodeCodePoint(c). e. For each
    //    code unit cu of codeUnits, do i. Set escaped to the string-concatenation
    //    of escaped and UnicodeEscape(cu). f. Return escaped.
    // 6. Return UTF16EncodeCodePoint(c).
    //
    // Steps 1-2 above are done by table lookup in kAsciiEscapes. For step 3,
    // matching otherPuncatuators, quotation mark, and ASCII whitespace is done by
    // table lookup in kAsciiEscapes. Non-ASCII whitespace and line terminators in
    // step 5 are matched manually below.

    let mut i = start;
    while i < UniqueArray::<u16, *const u16>::size(source) {
        let cu = *UniqueArray::<u16, *const u16>::base_op_index_usize_const_40485(source, i);
        let mut cp = cu as u32;
        let mut cmd = kNoEscape;
        if IsAscii(cu as u32) {
            cmd = *(kAsciiEscapes.p() as *const u8).offset(cu as isize);
        } else {
            if Utf16::IsLeadSurrogate(cu as i32) {
                if i.wrapping_add(1) < UniqueArray::<u16, *const u16>::size(source)
                    && Utf16::IsTrailSurrogate(*UniqueArray::<u16, *const u16>::base_op_index_usize_const_40485(
                        source,
                        i.wrapping_add(1),
                    ) as i32)
                {
                    // Surrogate pair. Combine them.
                    cp = Utf16::CombineSurrogatePair(
                        cu as u32,
                        *UniqueArray::<u16, *const u16>::base_op_index_usize_const_40485(source, i.wrapping_add(1))
                            as u32,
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
                IncrementalStringBuilder::Append_const_u16_const_u16(escaped_builder, cp as u16);
            } else {
                IncrementalStringBuilder::Append_const_u16_const_u16(escaped_builder, cu);
                IncrementalStringBuilder::Append_const_u16_const_u16(
                    escaped_builder,
                    *UniqueArray::<u16, *const u16>::base_op_index_usize_const_40485(source, i),
                );
            }
        } else if cmd == kEscapeToHex {
            // An escape to hex. Output \x or \u depending on how many code units.
            IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(
                escaped_builder,
                if cp <= 0xFF { c"\\x".as_ptr() as *const [i8; 3] } else { c"\\u".as_ptr() as *const [i8; 3] },
            );
            let hex = DoubleToRadixStringView(cp as f64, 16, double_to_radix_buffer);
            IncrementalStringBuilder::AppendString(escaped_builder, hex);
        } else {
            // A manual, non-hex escape. See table in kAsciiEscapes.
            IncrementalStringBuilder::AppendCharacter(escaped_builder, 92);
            IncrementalStringBuilder::AppendCharacter(escaped_builder, cmd);
        }
        i = i.wrapping_add(1);
    }
    IncrementalStringBuilder::Finish(escaped_builder, kThrowOnError)
}

/// https://tc39.es/ecma262/#sec-regexp.escape
pub unsafe fn Builtin_Impl_RegExpEscape(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.atOrUndefined(isolate, 1);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kRegExpEscape);
    // 1. If S is not a String, throw a TypeError exception.
    if !IsString(value.internal_op_deref_const_2e33d()) {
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
    let mut str_ = internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(value, SourceLocation::CurrentIfDebug());
    if String_::length(str_.internal_op_arrow_const_e867b().op_arrow()) == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string().base.base.base,
        );
    }
    let mut escaped = DirectHandle::<String_>::new();
    // A copy of the input characters is needed because RegExpEscapeImpl builds up
    // the escaped string using IncrementalStringBuilder, which may allocate.
    str_ = String_::Flatten_String__Handle(isolate, str_, allocation_type::kYoung);
    if String_::IsOneByteRepresentationUnderneath(str_.internal_op_deref_const_a21ff()) {
        let mut copy = UniqueArray::<u8, *const u8>::base_new_b2129();
        let _copy = rt::guard(&raw mut copy);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        {
            let mut t_2 = rt::room!(String__FlatContent);
            rt::temp!(t_1, UniqueArray<u8, *mut u8>);
            base_UniqueCopyOf_T_189_36b79::<u8>(
                t_1.p(),
                String__FlatContent::ToOneByteVector({
                    String_::GetFlatContent(
                        &raw mut t_2,
                        str_.internal_op_arrow_const_e867b().op_arrow(),
                        &raw const no_gc,
                    );
                    &raw mut t_2
                }),
            );
            UniqueArray::<u8, *const u8>::base_op_assign_T_85_ede2f(&raw mut copy, t_1.live());
        }
        let isolate_3 = isolate;
        if {
            rt::temp!(t_3, UniqueArray<u8, *const u8>);
            UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), &raw mut copy);
            !RegExpEscapeImpl_const_u8(isolate, t_3.live()).internal_To_T_const_289_0bbc7(&raw mut escaped)
        } {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    } else {
        let mut copy = UniqueArray::<u16, *const u16>::base_new_b2129();
        let _copy_2 = rt::guard(&raw mut copy);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        {
            let mut t_5 = rt::room!(String__FlatContent);
            rt::temp!(t_4, UniqueArray<u16, *mut u16>);
            base_UniqueCopyOf_T_189_36b79::<u16>(
                t_4.p(),
                String__FlatContent::ToUC16Vector({
                    String_::GetFlatContent(
                        &raw mut t_5,
                        str_.internal_op_arrow_const_e867b().op_arrow(),
                        &raw const no_gc,
                    );
                    &raw mut t_5
                }),
            );
            UniqueArray::<u16, *const u16>::base_op_assign_T_85_ede2f(&raw mut copy, t_4.live());
        }
        let isolate_4 = isolate;
        if {
            rt::temp!(t_6, UniqueArray<u16, *const u16>);
            UniqueArray::<u16, *const u16>::base_ctor_T_79_54fb1(t_6.p(), &raw mut copy);
            !RegExpEscapeImpl_const_u16(isolate, t_6.live()).internal_To_T_const_289_0bbc7(&raw mut escaped)
        } {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(escaped.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-regexp.escape
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RegExpEscape(args, isolate).base.ptr()
    }
}
