// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, array_vector};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_2, return_result_or_failure_2, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::numbers::conversions::{DOUBLE_TO_RADIX_MAX_CHARS, double_to_radix_string_view};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_js_receiver, is_string};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::char_predicates::{is_alpha_numeric, is_ascii, is_white_space_or_line_terminator};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 21.2 RegExp Objects

// -----------------------------------------------------------------------------
// ES6 section 21.2 RegExp Objects

pub unsafe fn builtin_impl_regexp_prototype_to_string(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_receiver(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"RegExp.prototype.toString".p(), AllocationType::Young),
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
    let recv = cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(args.receiver());
    if recv.deref().base.base.eq(isolate.regexp_function().prototype().base.base) {
        isolate.count_usage(UseCounterFeature::RegExpPrototypeToString);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_character(b'/');
    let mut source = Handle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        DirectHandle::from_handle(recv),
        DirectHandle::from_handle_internalized_string(isolate.factory().source_string()),
    )
    .to_2(source.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut source_str = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_2!(isolate, source_str.p(), Object::to_string_object_handle(isolate, source));
    builder.append_string_string(source_str);
    builder.append_character(b'/');
    let mut flags = Handle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        DirectHandle::from_handle(recv),
        DirectHandle::from_handle_internalized_string(isolate.factory().flags_string()),
    )
    .to_2(flags.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut flags_str = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_2!(isolate, flags_str.p(), Object::to_string_object_handle(isolate, flags));
    builder.append_string_string(flags_str);
    return_result_or_failure_2!(isolate, builder.finish(ShouldThrow::ThrowOnError));
}

impl CppBuiltin {
    pub unsafe fn RegExpPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // -----------------------------------------------------------------------------
        // ES6 section 21.2 RegExp Objects

        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_prototype_to_string(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture1_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            1,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture1Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture1_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture2_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            2,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture2Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture2_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture3_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            3,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture3Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture3_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture4_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            4,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture4Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture4_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture5_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            5,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture5Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture5_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture6_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            6,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture6Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture6_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture7_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            7,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture7Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture7_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture8_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            8,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture8Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture8_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture9_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            9,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture9Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture9_getter(args, isolate).ptr()
    }
}

// The properties `input` and `$_` are aliases for each other.  When this
// value is set, the value it is set to is coerced to a string.
// Getter and setter for the input.

// The properties `input` and `$_` are aliases for each other.  When this
// value is set, the value it is set to is coerced to a string.
// Getter and setter for the input.

pub unsafe fn builtin_impl_regexp_input_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    let match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    let last_input = match_info.last_input();
    TaggedObject::from_tagged_impl(
        (if is_undefined_object(last_input) {
            match_info.last_subject()
        } else {
            cast::<String, Object, _, Tagged<String>>(last_input)
        })
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpInputGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // The properties `input` and `$_` are aliases for each other.  When this
        // value is set, the value it is set to is coerced to a string.
        // Getter and setter for the input.

        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_input_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_input_setter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.at_or_undefined(isolate, 1);
    let mut str_ = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_2!(isolate, str_.p(), Object::to_string_object_handle(isolate, value));
    isolate
        .regexp_last_match_info()
        .set_last_input(TaggedObject::from_tagged_impl(str_.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpInputSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_input_setter(args, isolate).ptr()
    }
}

/// Getters for the static properties lastMatch, lastParen, leftContext, and
/// rightContext of the RegExp constructor.  The properties are computed based
/// on the captures array of the last successful match and the subject string
/// of the last successful match.
pub unsafe fn builtin_impl_regexp_last_match_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticPropertiesWithLastMatch);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(isolate.regexp_last_match_info()),
            0,
            Ptr::null(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLastMatchGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // Getters for the static properties lastMatch, lastParen, leftContext, and
        // rightContext of the RegExp constructor.  The properties are computed based
        // on the captures array of the last successful match and the subject string
        // of the last successful match.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_last_match_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_last_paren_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticProperties);
    let match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    let length = match_info.number_of_capture_registers();
    if length <= 2 {
        // No captures.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    rt::dcheck!(0 == length % 2);
    let last_capture = length / 2 - 1;
    // We match the SpiderMonkey behavior: return the substring defined by the
    // last pair (after the first pair) of elements of the capture array even if
    // it is empty.
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(isolate, match_info, last_capture, Ptr::null()).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLastParenGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_last_paren_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_left_context_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticPropertiesWithLastMatch);
    let match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    let start_index = match_info.capture(0);
    let last_subject = Handle_2::with_object(match_info.last_subject(), isolate);
    TaggedObject::from_tagged_impl(
        isolate.factory().new_sub_string_handle(last_subject, 0, start_index as u32).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLeftContextGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_left_context_getter(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_regexp_right_context_getter(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::RegExpStaticPropertiesWithLastMatch);
    let match_info = <DirectHandle<RegExpMatchInfo>>::from_handle(isolate.regexp_last_match_info());
    let start_index = match_info.capture(1);
    let last_subject = Handle_2::with_object(match_info.last_subject(), isolate);
    let len = last_subject.length() as i32;
    TaggedObject::from_tagged_impl(
        isolate.factory().new_sub_string_handle(last_subject, start_index as u32, len as u32).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpRightContextGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_right_context_getter(args, isolate).ptr()
    }
}

pub const NO_ESCAPE: u8 = 0;

pub const ESCAPE_TO_HEX: u8 = u8::MAX;

pub static ASCII_ESCAPES: rt::Const<[u8; 128]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 116, 110, 118, 102, 114, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255,
    255, 255, 36, 255, 255, 255, 40, 41, 42, 43, 255, 255, 46, 47, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255,
    255, 63, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 91, 92, 93, 94, 0, 255,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 123, 124, 125, 255, 0,
]);

pub unsafe fn regexp_escape_impl_u8(isolate: Ptr<Isolate>, source: Ptr<UniqueArray<u8>>) -> MaybeDirectHandle<String> {
    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
    let double_to_radix_buffer = array_vector(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    rt::local!(escaped_builder = IncrementalStringBuilder::construct(isolate));
    // 3. Let cpList be StringToCodePoints(S).
    // 4. For each code point c of cpList, do
    // (Done below.)

    let first_c = *source.index(0);
    let start: usize;
    if is_alpha_numeric(first_c as u32) {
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
        escaped_builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b"\\x\0")));
        let hex = double_to_radix_string_view(first_c as f64, 16, double_to_radix_buffer);
        escaped_builder.append_string(hex);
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
    // Steps 1-2 above are done by table lookup in ASCII_ESCAPES. For step 3,
    // matching otherPuncatuators, quotation mark, and ASCII whitespace is done by
    // table lookup in ASCII_ESCAPES. Non-ASCII whitespace and line terminators in
    // step 5 are matched manually below.

    let mut i = start;
    while i < source.size() {
        let cu = *source.index(i);
        let cp = cu as u32;
        let mut cmd = NO_ESCAPE;
        if is_ascii(cu as u32) {
            cmd = *ASCII_ESCAPES.p().cast::<u8>().offset(cu as isize);
        } else {
            // ASCII whitespace and line terminators are hardcoded in the
            // ASCII_ESCAPES table.
            if is_white_space_or_line_terminator(cp) {
                cmd = ESCAPE_TO_HEX;
            }
        }
        if cmd == NO_ESCAPE {
            // Code point does not need to be escaped.
            if cp == cu as u32 {
                escaped_builder.append::<u8>(cp as u8);
            } else {
                // DCHECK_LT(i, source.size());
                // DCHECK(unibrow::Utf16::is_surrogate_pair(cu, source[i]));
                // DCHECK_EQ(cp, unibrow::Utf16::combine_surrogate_pair(cu, source[i]));
                escaped_builder.append::<u8>(cu);
                escaped_builder.append::<u8>(*source.index(i));
            }
        } else if cmd == ESCAPE_TO_HEX {
            // An escape to hex. Output \x or \u depending on how many code units.
            escaped_builder.append_c_string_literal::<3, 3>(if cp <= 0xFF {
                Ptr::new(rt::literal(b"\\x\0"))
            } else {
                Ptr::new(rt::literal(b"\\u\0"))
            });
            let hex = double_to_radix_string_view(cp as f64, 16, double_to_radix_buffer);
            escaped_builder.append_string(hex);
        } else {
            // A manual, non-hex escape. See table in ASCII_ESCAPES.
            escaped_builder.append_character(92);
            escaped_builder.append_character(cmd);
        }
        i += 1;
    }
    escaped_builder.finish(ShouldThrow::ThrowOnError)
}

pub unsafe fn regexp_escape_impl_u16(
    isolate: Ptr<Isolate>,
    source: Ptr<UniqueArray<u16>>,
) -> MaybeDirectHandle<String> {
    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
    let double_to_radix_buffer = array_vector(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    rt::local!(escaped_builder = IncrementalStringBuilder::construct(isolate));
    escaped_builder.change_encoding();
    // 3. Let cpList be StringToCodePoints(S).
    // 4. For each code point c of cpList, do
    // (Done below.)

    let first_c = *source.index(0);
    let start: usize;
    if is_alpha_numeric(first_c as u32) {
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
        escaped_builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b"\\x\0")));
        let hex = double_to_radix_string_view(first_c as f64, 16, double_to_radix_buffer);
        escaped_builder.append_string(hex);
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
    // Steps 1-2 above are done by table lookup in ASCII_ESCAPES. For step 3,
    // matching otherPuncatuators, quotation mark, and ASCII whitespace is done by
    // table lookup in ASCII_ESCAPES. Non-ASCII whitespace and line terminators in
    // step 5 are matched manually below.

    let mut i = start;
    while i < source.size() {
        let cu = *source.index(i);
        let mut cp = cu as u32;
        let mut cmd = NO_ESCAPE;
        if is_ascii(cu as u32) {
            cmd = *ASCII_ESCAPES.p().cast::<u8>().offset(cu as isize);
        } else {
            if Utf16::is_lead_surrogate(cu as i32) {
                if i.wrapping_add(1) < source.size()
                    && Utf16::is_trail_surrogate(*source.index(i.wrapping_add(1)) as i32)
                {
                    // Surrogate pair. Combine them.
                    cp = Utf16::combine_surrogate_pair(cu as u32, *source.index(i.wrapping_add(1)) as u32) as u32;
                    i += 1;
                } else {
                    // Lone lead surrogate.
                    cmd = ESCAPE_TO_HEX;
                }
            } else if Utf16::is_trail_surrogate(cu as i32) {
                // Lone trailing surrogate.
                cmd = ESCAPE_TO_HEX;
            }
            // ASCII whitespace and line terminators are hardcoded in the
            // ASCII_ESCAPES table.
            if is_white_space_or_line_terminator(cp) {
                cmd = ESCAPE_TO_HEX;
            }
        }
        if cmd == NO_ESCAPE {
            // Code point does not need to be escaped.
            if cp == cu as u32 {
                escaped_builder.append_u16(cp as u16);
            } else {
                // DCHECK_LT(i, source.size());
                // DCHECK(unibrow::Utf16::is_surrogate_pair(cu, source[i]));
                // DCHECK_EQ(cp, unibrow::Utf16::combine_surrogate_pair(cu, source[i]));
                escaped_builder.append_u16(cu);
                escaped_builder.append_u16(*source.index(i));
            }
        } else if cmd == ESCAPE_TO_HEX {
            // An escape to hex. Output \x or \u depending on how many code units.
            escaped_builder.append_c_string_literal::<3, 3>(if cp <= 0xFF {
                Ptr::new(rt::literal(b"\\x\0"))
            } else {
                Ptr::new(rt::literal(b"\\u\0"))
            });
            let hex = double_to_radix_string_view(cp as f64, 16, double_to_radix_buffer);
            escaped_builder.append_string(hex);
        } else {
            // A manual, non-hex escape. See table in ASCII_ESCAPES.
            escaped_builder.append_character(92);
            escaped_builder.append_character(cmd);
        }
        i = i.wrapping_add(1);
    }
    escaped_builder.finish(ShouldThrow::ThrowOnError)
}

/// https://tc39.es/ecma262/#sec-regexp.escape
pub unsafe fn builtin_impl_regexp_escape(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.at_or_undefined(isolate, 1);
    isolate.count_usage(UseCounterFeature::RegExpEscape);
    // 1. If S is not a String, throw a TypeError exception.
    if !is_string(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ArgumentIsNonString,
                isolate.factory().input_string()
            )
        );
    }
    let mut str_ = cast::<String, Object, _, Handle_2<String>>(value);
    if str_.length() == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    let mut escaped = <DirectHandle<String>>::new();
    // A copy of the input characters is needed because regexp_escape_impl builds up
    // the escaped string using IncrementalStringBuilder, which may allocate.
    str_ = String::flatten_isolate_string_handle(isolate, str_, AllocationType::Young);
    if String::is_one_byte_representation_underneath(str_.deref()) {
        rt::scoped!(UniqueArray<u8>, copy = UniqueArray::<u8>::new());
        {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut t = str_.get_flat_content(no_gc.p()));
            rt::object!(UniqueArray<u8>, t_2 = unique_copy_of::<Vector<u8>, u8, Vector<u8>>(t.to_one_byte_vector()));
            copy.assign_2(t_2);
        }
        if {
            rt::temp!(t, UniqueArray<u8>);
            t.p().construct(copy.p());
            !regexp_escape_impl_u8(isolate, t.live()).to(escaped.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else {
        rt::scoped!(UniqueArray<u16>, copy = UniqueArray::<u16>::new());
        {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut t = str_.get_flat_content(no_gc.p()));
            rt::object!(UniqueArray<u16>, t_2 = unique_copy_of::<Vector<u16>, u16, Vector<u16>>(t.to_uc16_vector()));
            copy.assign_2(t_2);
        }
        if {
            rt::temp!(t, UniqueArray<u16>);
            t.p().construct(copy.p());
            !regexp_escape_impl_u16(isolate, t.live()).to(escaped.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(escaped.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-regexp.escape
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_escape(args, isolate).ptr()
    }
}
