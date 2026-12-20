// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp.cc

use std::ptr;
use crate::include::v8_isolate::UseCounterFeature;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::array_vector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, return_result_or_failure,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{DOUBLE_TO_RADIX_MAX_CHARS, double_to_radix_string_view};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_js_receiver, is_string};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::{ConsString, FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::char_predicates::{is_alpha_numeric, is_ascii, is_white_space_or_line_terminator};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::unicode::Utf16;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 21.2 RegExp Objects

// -----------------------------------------------------------------------------
// ES6 section 21.2 RegExp Objects

pub unsafe fn builtin_impl_regexp_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_receiver(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"RegExp.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let recv = cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(args.receiver());
    if recv.deref().base.base.eq(JSFunction::prototype(Isolate::regexp_function(isolate).arrow().arrow()).base.base) {
        Isolate::count_usage(isolate, UseCounterFeature::RegExpPrototypeToString);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_character(builder, b'/');
    let mut source = Handle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut source,
        JSReceiver::get_property(
            isolate,
            DirectHandle::from_handle(recv),
            DirectHandle::from_handle_internalized_string(FactoryBase::source_string::<Isolate>(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>))
        )
    );
    let mut source_str = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut source_str,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, source)
    );
    IncrementalStringBuilder::append_string_string(builder, source_str);
    IncrementalStringBuilder::append_character(builder, b'/');
    let mut flags = Handle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut flags,
        JSReceiver::get_property(
            isolate,
            DirectHandle::from_handle(recv),
            DirectHandle::from_handle_internalized_string(FactoryBase::flags_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    let mut flags_str = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut flags_str,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, flags)
    );
    IncrementalStringBuilder::append_string_string(builder, flags_str);
    return_result_or_failure!(isolate, IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError), String);
}

impl CppBuiltin {
    pub unsafe fn RegExpPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 21.2 RegExp Objects

        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_prototype_to_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture1_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            1,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture1Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture1_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture2_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            2,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture2Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture2_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture3_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            3,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture3Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture3_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture4_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            4,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture4Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture4_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture5_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            5,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture5Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture5_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture6_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            6,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture6Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture6_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture7_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            7,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture7Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture7_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture8_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            8,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture8Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture8_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_capture9_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            9,
            ptr::null_mut(),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpCapture9Getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_capture9_getter(args, isolate).base.ptr()
    }
}

// The properties `input` and `$_` are aliases for each other.  When this
// value is set, the value it is set to is coerced to a string.
// Getter and setter for the input.

// The properties `input` and `$_` are aliases for each other.  When this
// value is set, the value it is set to is coerced to a string.
// Getter and setter for the input.

pub unsafe fn builtin_impl_regexp_input_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    let obj = DirectHandle::<Object>::with_object_object(
        RegExpMatchInfo::last_input(Isolate::regexp_last_match_info(isolate).arrow().arrow()),
        isolate,
    );
    TaggedObject::from_tagged_impl(
        (if is_undefined_object(obj.deref_object()) {
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
        } else {
            cast::<String, Object, _, Tagged<String>>(obj.deref_object())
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

        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_input_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_input_setter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.at_or_undefined(isolate, 1);
    let mut str_ = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut str_,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, value)
    );
    RegExpMatchInfo::set_last_input(
        Isolate::regexp_last_match_info(isolate).arrow().arrow(),
        TaggedObject::from_tagged_impl(str_.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpInputSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_input_setter(args, isolate).base.ptr()
    }
}

/// Getters for the static properties lastMatch, lastParen, leftContext, and
/// rightContext of the RegExp constructor.  The properties are computed based
/// on the captures array of the last successful match and the subject string
/// of the last successful match.
pub unsafe fn builtin_impl_regexp_last_match_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticPropertiesWithLastMatch);
    TaggedObject::from_tagged_impl(
        Utils::generic_capture_getter(
            isolate,
            DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate)),
            0,
            ptr::null_mut(),
        )
        .deref()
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_last_match_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_last_paren_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticProperties);
    let match_info = DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate));
    let length = RegExpMatchInfo::number_of_capture_registers(match_info.arrow().arrow().arrow());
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
        Utils::generic_capture_getter(isolate, match_info, last_capture, ptr::null_mut()).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLastParenGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_last_paren_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_left_context_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticPropertiesWithLastMatch);
    let match_info = DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate));
    let start_index = RegExpMatchInfo::capture(match_info.arrow().arrow().arrow(), 0);
    let last_subject = Handle::with_object(RegExpMatchInfo::last_subject(match_info.arrow().arrow().arrow()), isolate);
    TaggedObject::from_tagged_impl(
        Factory::new_sub_string_handle(Isolate::factory(isolate), last_subject, 0, start_index as u32)
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpLeftContextGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_left_context_getter(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_regexp_right_context_getter(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::RegExpStaticPropertiesWithLastMatch);
    let match_info = DirectHandle::from_handle(Isolate::regexp_last_match_info(isolate));
    let start_index = RegExpMatchInfo::capture(match_info.arrow().arrow().arrow(), 1);
    let last_subject = Handle::with_object(RegExpMatchInfo::last_subject(match_info.arrow().arrow().arrow()), isolate);
    let len = String::length(last_subject.arrow().arrow()) as i32;
    TaggedObject::from_tagged_impl(
        Factory::new_sub_string_handle(Isolate::factory(isolate), last_subject, start_index as u32, len as u32)
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RegExpRightContextGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_right_context_getter(args, isolate).base.ptr()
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

pub unsafe fn regexp_escape_impl_u8(
    isolate: *mut Isolate,
    source: *mut UniqueArray<u8, *const u8>,
) -> MaybeDirectHandle<String> {
    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
    let double_to_radix_buffer = array_vector(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    rt::local!(escaped_builder = IncrementalStringBuilder::construct(isolate));
    // 3. Let cpList be StringToCodePoints(S).
    // 4. For each code point c of cpList, do
    // (Done below.)

    let first_c = *UniqueArray::index(source, 0);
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
        IncrementalStringBuilder::append_c_string_literal::<3, _>(escaped_builder, rt::literal(b"\\x\0"));
        let hex = double_to_radix_string_view(first_c as f64, 16, double_to_radix_buffer);
        IncrementalStringBuilder::append_string(escaped_builder, hex);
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
    while i < UniqueArray::size(source) {
        let cu = *UniqueArray::index(source, i);
        let cp = cu as u32;
        let mut cmd = NO_ESCAPE;
        if is_ascii(cu as u32) {
            cmd = *(ASCII_ESCAPES.p() as *const u8).offset(cu as isize);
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
                IncrementalStringBuilder::append::<u8>(escaped_builder, cp as u8);
            } else {
                // DCHECK_LT(i, source.size());
                // DCHECK(unibrow::Utf16::is_surrogate_pair(cu, source[i]));
                // DCHECK_EQ(cp, unibrow::Utf16::combine_surrogate_pair(cu, source[i]));
                IncrementalStringBuilder::append::<u8>(escaped_builder, cu);
                IncrementalStringBuilder::append::<u8>(escaped_builder, *UniqueArray::index(source, i));
            }
        } else if cmd == ESCAPE_TO_HEX {
            // An escape to hex. Output \x or \u depending on how many code units.
            IncrementalStringBuilder::append_c_string_literal::<3, 3>(
                escaped_builder,
                if cp <= 0xFF { rt::literal(b"\\x\0") } else { rt::literal(b"\\u\0") },
            );
            let hex = double_to_radix_string_view(cp as f64, 16, double_to_radix_buffer);
            IncrementalStringBuilder::append_string(escaped_builder, hex);
        } else {
            // A manual, non-hex escape. See table in ASCII_ESCAPES.
            IncrementalStringBuilder::append_character(escaped_builder, 92);
            IncrementalStringBuilder::append_character(escaped_builder, cmd);
        }
        i += 1;
    }
    IncrementalStringBuilder::finish(escaped_builder, ShouldThrow::ThrowOnError)
}

pub unsafe fn regexp_escape_impl_u16(
    isolate: *mut Isolate,
    source: *mut UniqueArray<u16, *const u16>,
) -> MaybeDirectHandle<String> {
    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
    let double_to_radix_buffer = array_vector(double_to_radix_chars);
    // 2. Let escaped be the empty String.
    rt::local!(escaped_builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::change_encoding(escaped_builder);
    // 3. Let cpList be StringToCodePoints(S).
    // 4. For each code point c of cpList, do
    // (Done below.)

    let first_c = *UniqueArray::index(source, 0);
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
        IncrementalStringBuilder::append_c_string_literal::<3, _>(escaped_builder, rt::literal(b"\\x\0"));
        let hex = double_to_radix_string_view(first_c as f64, 16, double_to_radix_buffer);
        IncrementalStringBuilder::append_string(escaped_builder, hex);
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
    while i < UniqueArray::size(source) {
        let cu = *UniqueArray::index(source, i);
        let mut cp = cu as u32;
        let mut cmd = NO_ESCAPE;
        if is_ascii(cu as u32) {
            cmd = *(ASCII_ESCAPES.p() as *const u8).offset(cu as isize);
        } else {
            if Utf16::is_lead_surrogate(cu as i32) {
                if i.wrapping_add(1) < UniqueArray::size(source)
                    && Utf16::is_trail_surrogate(*UniqueArray::index(source, i.wrapping_add(1)) as i32)
                {
                    // Surrogate pair. Combine them.
                    cp = Utf16::combine_surrogate_pair(cu as u32, *UniqueArray::index(source, i.wrapping_add(1)) as u32)
                        as u32;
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
                IncrementalStringBuilder::append_u16(escaped_builder, cp as u16);
            } else {
                // DCHECK_LT(i, source.size());
                // DCHECK(unibrow::Utf16::is_surrogate_pair(cu, source[i]));
                // DCHECK_EQ(cp, unibrow::Utf16::combine_surrogate_pair(cu, source[i]));
                IncrementalStringBuilder::append_u16(escaped_builder, cu);
                IncrementalStringBuilder::append_u16(escaped_builder, *UniqueArray::index(source, i));
            }
        } else if cmd == ESCAPE_TO_HEX {
            // An escape to hex. Output \x or \u depending on how many code units.
            IncrementalStringBuilder::append_c_string_literal::<3, 3>(
                escaped_builder,
                if cp <= 0xFF { rt::literal(b"\\x\0") } else { rt::literal(b"\\u\0") },
            );
            let hex = double_to_radix_string_view(cp as f64, 16, double_to_radix_buffer);
            IncrementalStringBuilder::append_string(escaped_builder, hex);
        } else {
            // A manual, non-hex escape. See table in ASCII_ESCAPES.
            IncrementalStringBuilder::append_character(escaped_builder, 92);
            IncrementalStringBuilder::append_character(escaped_builder, cmd);
        }
        i = i.wrapping_add(1);
    }
    IncrementalStringBuilder::finish(escaped_builder, ShouldThrow::ThrowOnError)
}

/// https://tc39.es/ecma262/#sec-regexp.escape
pub unsafe fn builtin_impl_regexp_escape(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.at_or_undefined(isolate, 1);
    Isolate::count_usage(isolate, UseCounterFeature::RegExpEscape);
    // 1. If S is not a String, throw a TypeError exception.
    if !is_string(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::ArgumentIsNonString,
                FactoryBase::input_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            )
        );
    }
    let mut str_ = cast::<String, Object, _, Handle<String>>(value);
    if String::length(str_.arrow().arrow()) == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_string().base.base.base);
    }
    let mut escaped = DirectHandle::<String>::new();
    // A copy of the input characters is needed because regexp_escape_impl builds up
    // the escaped string using IncrementalStringBuilder, which may allocate.
    str_ = String::flatten_isolate::<_, Handle<ConsString>>(isolate, str_, AllocationType::Young);
    if String::is_one_byte_representation_underneath(str_.deref()) {
        rt::scoped!(UniqueArray<u8, *const u8>, copy = UniqueArray::<u8, *const u8>::new());
        let no_gc = DisallowGarbageCollection::new();
        {
            let mut t = rt::room!(FlatContent);
            rt::temp!(t_2, UniqueArray<u8>);
            unique_copy_of(
                t_2.p(),
                FlatContent::to_one_byte_vector({
                    String::get_flat_content(&raw mut t, str_.arrow().arrow(), &raw const no_gc);
                    &raw mut t
                }),
            );
            UniqueArray::<u8, *const u8>::assign_2(&raw mut copy, t_2.live());
        }
        if {
            rt::temp!(t, UniqueArray<u8, *const u8>);
            UniqueArray::construct(t.p(), &raw mut copy);
            !regexp_escape_impl_u8(isolate, t.live()).to(&raw mut escaped)
        } {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    } else {
        rt::scoped!(UniqueArray<u16, *const u16>, copy = UniqueArray::<u16, *const u16>::new());
        let no_gc = DisallowGarbageCollection::new();
        {
            let mut t = rt::room!(FlatContent);
            rt::temp!(t_2, UniqueArray<u16>);
            unique_copy_of(
                t_2.p(),
                FlatContent::to_uc16_vector({
                    String::get_flat_content(&raw mut t, str_.arrow().arrow(), &raw const no_gc);
                    &raw mut t
                }),
            );
            UniqueArray::<u16, *const u16>::assign_2(&raw mut copy, t_2.live());
        }
        if {
            rt::temp!(t, UniqueArray<u16, *const u16>);
            UniqueArray::construct(t.p(), &raw mut copy);
            !regexp_escape_impl_u16(isolate, t.live()).to(&raw mut escaped)
        } {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(escaped.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RegExpEscape(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-regexp.escape
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_regexp_escape(args, isolate).base.ptr()
    }
}
