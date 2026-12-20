// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::ICU_COLLATOR_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, just_move};
use crate::lib::ctype::isalpha;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{ADAPT, AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, assign_return_failure_on_exception_4, maybe_return, return_result_or_failure,
    return_result_or_failure_2, return_result_or_failure_3, return_result_or_failure_4,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, New_4, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_display_names;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_js_collator, is_js_date_time_format, is_js_date_time_format_heap_object, is_js_display_names,
    is_js_duration_format, is_js_list_format, is_js_locale, is_js_number_format, is_js_object, is_js_plural_rules,
    is_js_receiver, is_js_relative_time_format, is_js_segment_iterator, is_js_segmenter, is_js_segments,
    is_jsv8_break_iterator, is_seq_one_byte_string, is_string,
};
use crate::src::objects::intl_objects::{
    CompareStringsOptions, IcuBreakIteratorWithText, Intl, bound_function_context_slot,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_date_time_format::{JSDateTimeFormat, Make};
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::JSSegmentIterator;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, Managed, ManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined, is_undefined_object};
use crate::src::objects::option_utils::coerce_options_to_object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedJSFunctionUndefined, TaggedObject, TaggedUndefinedUnionJSFunction};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;

/// https://tc39.es/ecma262/#sec-string.prototype.touppercase
pub unsafe fn builtin_impl_string_prototype_to_upper_case_intl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if is_null_or_undefined(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.toUpperCase".as_ptr(),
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
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle(&raw mut string) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    return_result_or_failure_2!(Intl::convert_to_upper(isolate, string), isolate);
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToUpperCaseIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.touppercase
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_to_upper_case_intl(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.prototype.normalize
pub unsafe fn builtin_impl_string_prototype_normalize_intl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::StringNormalize);
    if is_null_or_undefined(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.normalize".as_ptr(),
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
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle(&raw mut string) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let form_input = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_2!(Intl::normalize(isolate, string, form_input), isolate);
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeNormalizeIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.normalize
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_normalize_intl(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sup-properties-of-the-string-prototype-object
/// https://tc39.es/ecma402/section 19.1.1.
///   String.prototype.localeCompare ( that [ , locales [ , options ] ] )
/// This implementation supersedes the definition provided in ES6.
pub unsafe fn builtin_impl_string_prototype_locale_compare_intl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::StringLocaleCompare);
    if is_null_or_undefined(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        *BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD.p(),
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
    let mut str1 = DirectHandle::<String>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle(&raw mut str1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut str2 = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut str2,
        Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1)),
        isolate
    );
    let mut result = Intl::string_locale_compare(
        isolate,
        str1,
        str2,
        DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3)),
        *BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD.p(),
    );
    if !result.base.base.base.base.base.has_value() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // The localeCompare inline fast path (StringLocaleCompareIntlOp) types
    // the result as kMinusOneOrZeroOrOne; keep this in sync with ICU's
    // UCollationResult enum.
    TaggedObject::from_tagged_impl(Smi::from_int(*optional::<i32>::value_mut(&raw mut result)).base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeLocaleCompareIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-properties-of-the-string-prototype-object
        // https://tc39.es/ecma402/section 19.1.1.
        //   String.prototype.localeCompare ( that [ , locales [ , options ] ] )
        // This implementation supersedes the definition provided in ES6.
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_locale_compare_intl(args, isolate).base.ptr()
    }
}

pub static BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD: rt::Const<*const i8> =
    rt::Const::new(c"String.prototype.localeCompare".as_ptr());

pub unsafe fn builtin_impl_v8_break_iterator_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.v8BreakIterator.supportedLocalesOf".as_ptr(),
            JSV8BreakIterator::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_supported_locales_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
pub unsafe fn builtin_impl_number_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.NumberFormat.supportedLocalesOf".as_ptr(),
            JSNumberFormat::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn NumberFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_supported_locales_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
pub unsafe fn builtin_impl_number_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_number_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let number_format =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSNumberFormat>, JSNumberFormat, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let x: Handle<Object> = if args.length() >= 2 {
        args.at::<Object>(1)
    } else {
        Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::nan_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    };
    return_result_or_failure_4!(
        JSNumberFormat::format_to_parts(isolate, DirectHandle::<JSNumberFormat>::from_handle(number_format), x),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_to_parts(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn DateTimeFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.resolvedOptions".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_receiver(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let format_holder =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(args.receiver());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut date_time_format = DirectHandle::<JSDateTimeFormat>::new();
    assign_return_failure_on_exception!(
        &raw mut date_time_format,
        JSDateTimeFormat::unwrap_date_time_format(isolate, format_holder),
        isolate
    );
    return_result_or_failure_3!(JSDateTimeFormat::resolved_options(isolate, date_time_format), isolate);
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
    pub unsafe fn DateTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.DateTimeFormat.supportedLocalesOf".as_ptr(),
            JSDateTimeFormat::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formattoparts
    pub unsafe fn DateTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formattoparts
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format_to_parts(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.formatToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let date_format_holder =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSObject>, JSObject, UnionHeapNumberBigInt>(args.receiver());
    let factory = Isolate::factory(isolate);
    if !is_js_date_time_format_heap_object(date_format_holder.deref().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_object(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        method_name,
                        AllocationType::Young,
                    ),
                    date_format_holder,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let dtf = cast::<Handle<JSObject>, Handle<JSDateTimeFormat>, JSDateTimeFormat, JSObject>(date_format_holder);
    let x = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_4!(
        JSDateTimeFormat::format_to_parts(
            isolate,
            DirectHandle::<JSDateTimeFormat>::from_handle(dtf),
            x,
            false,
            method_name
        ),
        isolate
    );
}

/// Common code for DateTimeFormatPrototypeFormatRange(|ToParts)
pub unsafe fn date_time_format_range_js_array(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !is_js_date_time_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let dtf = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDateTimeFormat>, JSDateTimeFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let end_date = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start_date.deref_object()) || is_undefined_object(end_date.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    return_result_or_failure_4!(
        JSDateTimeFormat::format_range_to_parts(
            isolate,
            DirectHandle::<JSDateTimeFormat>::from_handle(dtf),
            start_date,
            end_date,
            method_name
        ),
        isolate
    );
}

pub unsafe fn date_time_format_range_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !is_js_date_time_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let dtf = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDateTimeFormat>, JSDateTimeFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let end_date = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start_date.deref_object()) || is_undefined_object(end_date.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidTimeValue).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    return_result_or_failure_2!(
        JSDateTimeFormat::format_range(
            isolate,
            DirectHandle::<JSDateTimeFormat>::from_handle(dtf),
            start_date,
            end_date,
            method_name
        ),
        isolate
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrange
    pub unsafe fn DateTimeFormatPrototypeFormatRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrange
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format_range(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format_range(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.formatRange".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    date_time_format_range_string(args, isolate, method_name)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrangetoparts
    pub unsafe fn DateTimeFormatPrototypeFormatRangeToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrangetoparts
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format_range_to_parts(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format_range_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.formatRangeToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    date_time_format_range_js_array(args, isolate, method_name)
}

pub unsafe fn create_bound_function(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    builtin: Builtin,
    len: i32,
) -> DirectHandle<JSFunction> {
    let native_context =
        DirectHandle::<NativeContext>::with_object(Context::native_context(Isolate::context(isolate).arrow()), isolate);
    let context =
        Factory::new_builtin_context(Isolate::factory(isolate), native_context, bound_function_context_slot::LENGTH);
    Context::set_no_cell(
        context.arrow().arrow().arrow(),
        bound_function_context_slot::BOUND_FUNCTION,
        TaggedObject::from_tagged_impl(object.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin,
        len,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    {
        rt::local!(t = JSFunctionBuilder::construct(isolate, info, context));
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(
            t,
            DirectHandle::<Map>::from_handle(Isolate::function_without_prototype_map(isolate)),
        )))
    }
}

/// *
/// Common code shared between DateTimeFormatConstructor and
/// NumberFormatConstructor
pub unsafe fn legacy_format_constructor<T: Copy>(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: UseCounterFeature,
    constructor: DirectHandle<UnionHeapNumberBigInt>,
    method_name: *const i8,
) -> TaggedObject
where
    T: Make,
    DirectHandle<UnionHeapNumberBigInt>: New_4<T>,
{
    Isolate::count_usage(isolate, feature);
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be new_target.
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        DirectHandle::<JSReceiver>::from_handle_js_function(args.target())
    } else {
        DirectHandle::<JSReceiver>::from_handle(cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = DirectHandle::<Map>::new();
    assign_return_failure_on_exception_2!(
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target),
        isolate
    );
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = DirectHandle::<T>::new();
    assign_return_failure_on_exception!(
        &raw mut format,
        <T as Make>::make(isolate, map, locales, options, method_name),
        isolate
    );
    // 4. Let this be the this value.
    if is_undefined(args.new_target().deref_heap_object()) {
        let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.receiver());
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(
            &raw mut ordinary_has_instance_obj,
            Object::ordinary_has_instance(isolate, constructor, receiver),
            isolate
        );
        if Object::boolean_value::<Isolate>(ordinary_has_instance_obj.deref_object(), isolate) {
            if !is_js_receiver(receiver.deref_3().base) {
                return Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_and_args_string::<
                            DirectHandle<UnionHeapNumberBigInt>,
                            UnionHeapNumberBigInt,
                        >(
                            Isolate::factory(isolate),
                            MessageTemplate::IncompatibleMethodReceiver,
                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                method_name,
                                AllocationType::Young,
                            ),
                            receiver,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            let rec = cast::<
                DirectHandle<UnionHeapNumberBigInt>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                UnionHeapNumberBigInt,
            >(receiver);
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(
                &raw mut desc,
                <DirectHandle<UnionHeapNumberBigInt> as New_4<T>>::new(format),
            );
            PropertyDescriptor::set_writable(&raw mut desc, false);
            PropertyDescriptor::set_enumerable(&raw mut desc, false);
            PropertyDescriptor::set_configurable(&raw mut desc, false);
            let success = JSReceiver::define_own_property(
                isolate,
                rec,
                DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::intl_fallback_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                &raw mut desc,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            );
            maybe_return!(
                success,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
            );
            check!(Maybe::<bool>::from_just(&raw const success), c"success.FromJust()");
            // b. b. Return this.
            return receiver.deref_3().base;
        }
    }
    // 6. Return format.
    TaggedObject::from_tagged_impl(format.deref().base.base)
}

/// *
/// Common code shared by ListFormat, RelativeTimeFormat, PluralRules, and
/// Segmenter
pub unsafe fn disallow_call_constructor<T: Copy>(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: UseCounterFeature,
    method_name: *const i8,
) -> TaggedObject
where
    T: js_display_names::Make,
{
    Isolate::count_usage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::ConstructorNotFunction,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let new_target =
        DirectHandle::<JSReceiver>::from_handle(
            cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(args.new_target()),
        );
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    assign_return_failure_on_exception_2!(
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target),
        isolate
    );
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<T>::new();
    if !<T as js_display_names::Make>::make(isolate, map, locales, options, method_name).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

/// *
/// Common code shared by Collator and V8BreakIterator
pub unsafe fn call_or_construct_constructor_js_collator(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        DirectHandle::<JSReceiver>::from_handle_js_function(args.target())
    } else {
        DirectHandle::<JSReceiver>::from_handle(cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    assign_return_failure_on_exception_2!(
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target),
        isolate
    );
    let mut result = Handle::<JSCollator>::new();
    if !JSCollator::make(isolate, map, locales, options, method_name).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn call_or_construct_constructor_jsv8_break_iterator(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        DirectHandle::<JSReceiver>::from_handle_js_function(args.target())
    } else {
        DirectHandle::<JSReceiver>::from_handle(cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    assign_return_failure_on_exception_2!(
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target),
        isolate
    );
    let mut result = DirectHandle::<JSV8BreakIterator>::new();
    if !JSV8BreakIterator::make(isolate, map, locales, options, method_name).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    // Intl.DisplayNames

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn DisplayNamesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Intl.DisplayNames

        // https://tc39.es/ecma402/#sec-Intl.DisplayNames
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSDisplayNames>(
        args,
        isolate,
        UseCounterFeature::DisplayNames,
        c"Intl.DisplayNames".as_ptr(),
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
    pub unsafe fn DisplayNamesPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_display_names(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DisplayNames.prototype.resolvedOptions".as_ptr(),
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
    let holder = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDisplayNames>, JSDisplayNames, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    TaggedObject::from_tagged_impl(
        JSDisplayNames::resolved_options(isolate, DirectHandle::<JSDisplayNames>::from_handle(holder))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.supportedLocalesOf
    pub unsafe fn DisplayNamesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.supportedLocalesOf
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.DisplayNames.supportedLocalesOf".as_ptr(),
            JSDisplayNames::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn DisplayNamesPrototypeOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_prototype_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_prototype_of(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_display_names(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DisplayNames.prototype.of".as_ptr(),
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
    let holder = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDisplayNames>, JSDisplayNames, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    let code_obj = args.at_or_undefined(isolate, 1);
    return_result_or_failure!(
        JSDisplayNames::of(isolate, DirectHandle::<JSDisplayNames>::from_handle(holder), code_obj),
        isolate
    );
}

impl CppBuiltin {
    //
    // Intl.DurationFormat
    //

    /// https://tc39.es/ecma402/#sec-intl-durationformat-constructor
    pub unsafe fn DurationFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.DurationFormat
        //

        // https://tc39.es/ecma402/#sec-intl-durationformat-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSDurationFormat>(
        args,
        isolate,
        UseCounterFeature::DurationFormat,
        c"Intl.DurationFormat".as_ptr(),
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.resolvedOptions
    pub unsafe fn DurationFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.resolvedOptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DurationFormat.prototype.resolvedOptions".as_ptr(),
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
    let holder = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDurationFormat>, JSDurationFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    TaggedObject::from_tagged_impl(
        JSDurationFormat::resolved_options(isolate, DirectHandle::<JSDurationFormat>::from_handle(holder))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.supportedLocalesOf
    pub unsafe fn DurationFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.supportedLocalesOf
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.DurationFormat.supportedLocalesOf".as_ptr(),
            JSDurationFormat::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.format
    pub unsafe fn DurationFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.format
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_format(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_format(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DurationFormat.prototype.format".as_ptr(),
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
    let holder = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDurationFormat>, JSDurationFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure_2!(
        JSDurationFormat::format(
            isolate,
            DirectHandle::<JSDurationFormat>::from_handle(holder),
            DirectHandle::<Object>::from_handle(value)
        ),
        isolate
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
    pub unsafe fn DurationFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_format_to_parts(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DurationFormat.prototype.formatToParts".as_ptr(),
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
    let holder = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSDurationFormat>, JSDurationFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure_4!(
        JSDurationFormat::format_to_parts(
            isolate,
            DirectHandle::<JSDurationFormat>::from_handle(holder),
            DirectHandle::<Object>::from_handle(value)
        ),
        isolate
    );
}

//
// Intl.NumberFormat
//

//
// Intl.NumberFormat
//

/// https://tc39.es/ecma402/#sec-intl.numberformat
pub unsafe fn builtin_impl_number_format_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    legacy_format_constructor::<JSNumberFormat>(
        args,
        isolate,
        UseCounterFeature::NumberFormat,
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_function(Isolate::intl_number_format_function(isolate)),
        c"Intl.NumberFormat".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn NumberFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.NumberFormat
        //

        // https://tc39.es/ecma402/#sec-intl.numberformat
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
pub unsafe fn builtin_impl_number_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.resolvedOptions".as_ptr();
    // 1. Let nf be the this value.
    // 2. If Type(nf) is not Object, throw a TypeError exception.
    if !is_js_receiver(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let number_format_holder =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(args.receiver());
    // 3. Let nf be ? UnwrapNumberFormat(nf)
    let mut number_format = DirectHandle::<JSNumberFormat>::new();
    assign_return_failure_on_exception!(
        &raw mut number_format,
        JSNumberFormat::unwrap_number_format(isolate, DirectHandle::<JSReceiver>::from_handle(number_format_holder)),
        isolate
    );
    TaggedObject::from_tagged_impl(JSNumberFormat::resolved_options(isolate, number_format).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
pub unsafe fn builtin_impl_number_format_prototype_format_number(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.NumberFormat.prototype.format".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let nf be the this value.
    // 2. If Type(nf) is not Object, throw a TypeError exception.
    if !is_js_receiver(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let receiver =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(args.receiver());
    // 3. Let nf be ? UnwrapNumberFormat(nf).
    let mut number_format = DirectHandle::<JSNumberFormat>::new();
    assign_return_failure_on_exception!(
        &raw mut number_format,
        JSNumberFormat::unwrap_number_format(isolate, DirectHandle::<JSReceiver>::from_handle(receiver)),
        isolate
    );
    let bound_format = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSNumberFormat::bound_format(number_format.arrow().arrow().arrow()).base.base),
        isolate,
    );
    // 4. If nf.[[BoundFormat]] is undefined, then
    if !is_undefined_object(bound_format.deref_object()) {
        // 5. Return nf.[[BoundFormat]].
        return bound_format.deref_object();
    }
    let new_bound_format_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_number_format(number_format),
        builtin::NumberFormatInternalFormatNumber,
        1,
    );
    // 4. c. Set nf.[[BoundFormat]] to F.
    JSNumberFormat::set_bound_format(
        number_format.arrow().arrow().arrow(),
        TaggedJSFunctionUndefined::from_tagged::<JSFunction>(new_bound_format_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 5. Return nf.[[BoundFormat]].
    TaggedObject::from_tagged_impl(new_bound_format_function.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_number(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-number-format-functions
pub unsafe fn builtin_impl_number_format_internal_format_number(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    // 1. Let nf be F.[[NumberFormat]].
    // 2. Assert: Type(nf) is Object and nf has an
    //    [[InitializedNumberFormat]] internal slot.
    let number_format = DirectHandle::<JSNumberFormat>::with_object(
        cast::<TaggedObject, Tagged<JSNumberFormat>, JSNumberFormat, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    // 3. If value is not provided, let value be undefined.
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure_2!(JSNumberFormat::number_format_function(isolate, number_format, value), isolate);
}

impl CppBuiltin {
    pub unsafe fn NumberFormatInternalFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-number-format-functions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_internal_format_number(args, isolate).base.ptr()
    }
}

/// Common code for NumberFormatPrototypeFormatRange(|ToParts)
pub unsafe fn number_format_range_js_array(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !is_js_number_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let nf = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSNumberFormat>, JSNumberFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    let start = args.at_or_undefined(isolate, 1);
    let end = args.at_or_undefined(isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if is_undefined_object(start.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_string::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"start\0"), AllocationType::Young),
                    start,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_undefined_object(end.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_string::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"end\0"), AllocationType::Young),
                    end,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    return_result_or_failure_4!(
        JSNumberFormat::format_numeric_range_to_parts(
            isolate,
            DirectHandle::<JSNumberFormat>::from_handle(nf),
            start,
            end
        ),
        isolate
    );
}

pub unsafe fn number_format_range_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !is_js_number_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let nf = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSNumberFormat>, JSNumberFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    let start = args.at_or_undefined(isolate, 1);
    let end = args.at_or_undefined(isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if is_undefined_object(start.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_string::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"start\0"), AllocationType::Young),
                    start,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_undefined_object(end.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_string::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"end\0"), AllocationType::Young),
                    end,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    return_result_or_failure_2!(
        JSNumberFormat::format_numeric_range(isolate, DirectHandle::<JSNumberFormat>::from_handle(nf), start, end),
        isolate
    );
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
pub unsafe fn builtin_impl_number_format_prototype_format_range(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatRange".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    number_format_range_string(args, isolate, method_name)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_range(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
pub unsafe fn builtin_impl_number_format_prototype_format_range_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatRangeToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    number_format_range_js_array(args, isolate, method_name)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatRangeToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_range_to_parts(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat
    pub unsafe fn DateTimeFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    legacy_format_constructor::<JSDateTimeFormat>(
        args,
        isolate,
        UseCounterFeature::DateTimeFormat,
        DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_function(Isolate::intl_date_time_format_function(
            isolate,
        )),
        c"Intl.DateTimeFormat".as_ptr(),
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
    pub unsafe fn DateTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.DateTimeFormat.prototype.format".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let dtf be this value.
    // 2. If Type(dtf) is not Object, throw a TypeError exception.
    if !is_js_receiver(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let receiver =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(args.receiver());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut format = DirectHandle::<JSDateTimeFormat>::new();
    assign_return_failure_on_exception!(
        &raw mut format,
        JSDateTimeFormat::unwrap_date_time_format(isolate, receiver),
        isolate
    );
    let bound_format = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSDateTimeFormat::bound_format(format.arrow().arrow().arrow()).base.base),
        isolate,
    );
    // 4. If dtf.[[BoundFormat]] is undefined, then
    if !is_undefined_object(bound_format.deref_object()) {
        // 5. Return dtf.[[BoundFormat]].
        return bound_format.deref_object();
    }
    let new_bound_format_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_date_time_format(format),
        builtin::DateTimeFormatInternalFormat,
        1,
    );
    // 4.c. Set dtf.[[BoundFormat]] to F.
    JSDateTimeFormat::set_bound_format(
        format.arrow().arrow().arrow(),
        TaggedJSFunctionUndefined::from_tagged::<JSFunction>(new_bound_format_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 5. Return dtf.[[BoundFormat]].
    TaggedObject::from_tagged_impl(new_bound_format_function.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-datetime-format-functions
    pub unsafe fn DateTimeFormatInternalFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-datetime-format-functions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_internal_format(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_internal_format(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    // 1. Let dtf be F.[[DateTimeFormat]].
    // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
    // internal slot.
    let date_format_holder = DirectHandle::<JSDateTimeFormat>::with_object(
        cast::<TaggedObject, Tagged<JSDateTimeFormat>, JSDateTimeFormat, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    let date = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_2!(
        JSDateTimeFormat::date_time_format(isolate, date_format_holder, date, c"DateTime Format Functions".as_ptr()),
        isolate
    );
}

/// https://tc39.es/ecma402/#sec-intl.getcanonicallocales
pub unsafe fn builtin_impl_intl_get_canonical_locales(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_4!(Intl::get_canonical_locales(isolate, locales), isolate);
}

impl CppBuiltin {
    pub unsafe fn IntlGetCanonicalLocales(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.getcanonicallocales
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_intl_get_canonical_locales(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.supportedvaluesof
pub unsafe fn builtin_impl_intl_supported_values_of(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_4!(Intl::supported_values_of(isolate, locales), isolate);
}

impl CppBuiltin {
    pub unsafe fn IntlSupportedValuesOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.supportedvaluesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_intl_supported_values_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl-listformat-constructor
pub unsafe fn builtin_impl_list_format_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSListFormat>(args, isolate, UseCounterFeature::ListFormat, c"Intl.ListFormat".as_ptr())
}

impl CppBuiltin {
    pub unsafe fn ListFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl-listformat-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.listformat.prototype.resolvedoptions
pub unsafe fn builtin_impl_list_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_list_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.ListFormat.prototype.resolvedOptions".as_ptr(),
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
    let format_holder = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSListFormat>, JSListFormat, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    TaggedObject::from_tagged_impl(
        JSListFormat::resolved_options(isolate, DirectHandle::<JSListFormat>::from_handle(format_holder))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn ListFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.listformat.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
pub unsafe fn builtin_impl_list_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.ListFormat.supportedLocalesOf".as_ptr(),
            JSListFormat::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn ListFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_supported_locales_of(args, isolate).base.ptr()
    }
}

//
// Intl.Locale implementation
//

//
// Intl.Locale implementation
//

/// https://tc39.es/ecma402/#sec-intl-locale-constructor
pub unsafe fn builtin_impl_locale_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Locale);
    let method_name: *const i8 = c"Intl.Locale".as_ptr();
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::ConstructorNotFunction,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::from_handle(args.target());
    let new_target =
        DirectHandle::<JSReceiver>::from_handle(
            cast::<Handle<HeapObject>, Handle<JSReceiver>, JSReceiver, HeapObject>(args.new_target()),
        );
    let tag = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    // 6. Let locale be ? OrdinaryCreateFromConstructor(NewTarget,
    // %LocalePrototype%, internalSlotsList).
    assign_return_failure_on_exception_2!(
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target),
        isolate
    );
    // 7. If Type(tag) is not String or Object, throw a TypeError exception.
    if !is_string(tag.deref_object()) && !is_js_receiver(tag.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::LocaleNotEmpty).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut locale_string = DirectHandle::<String>::new();
    // 8. If Type(tag) is Object and tag has an [[InitializedLocale]] internal
    // slot, then
    if is_js_locale(tag.deref_object()) {
        // a. Let tag be tag.[[Locale]].
        locale_string = JSLocale::to_string_isolate(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSLocale>, JSLocale, Object>(tag),
        );
    } else {
        // 9. Else,
        // a. Let tag be ? ToString(tag).
        assign_return_failure_on_exception!(
            &raw mut locale_string,
            Object::to_string_object_direct_handle(isolate, tag),
            isolate
        );
    }
    // 10. Set options to ? CoerceOptionsToObject(options).
    let mut options_object = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        &raw mut options_object,
        coerce_options_to_object(isolate, options, method_name),
        isolate
    );
    let mut result = DirectHandle::<JSLocale>::new();
    if !JSLocale::make(isolate, map, locale_string, options_object).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn LocaleConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.Locale implementation
        //

        // https://tc39.es/ecma402/#sec-intl-locale-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
pub unsafe fn builtin_impl_locale_prototype_maximize(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.maximize".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    let mut result = DirectHandle::<JSLocale>::new();
    if !JSLocale::maximize(isolate, DirectHandle::<JSLocale>::from_handle(locale)).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMaximize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_maximize(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
pub unsafe fn builtin_impl_locale_prototype_minimize(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.minimize".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    let mut result = DirectHandle::<JSLocale>::new();
    if !JSLocale::minimize(isolate, DirectHandle::<JSLocale>::from_handle(locale)).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMinimize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_minimize(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
pub unsafe fn builtin_impl_locale_prototype_get_calendars(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getCalendars".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure_4!(
        JSLocale::get_calendars(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCalendars(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_calendars(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
pub unsafe fn builtin_impl_locale_prototype_get_collations(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getCollations".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure_4!(
        JSLocale::get_collations(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCollations(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_collations(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
pub unsafe fn builtin_impl_locale_prototype_get_hour_cycles(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getHourCycles".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure_4!(
        JSLocale::get_hour_cycles(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetHourCycles(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_hour_cycles(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
pub unsafe fn builtin_impl_locale_prototype_get_numbering_systems(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getNumberingSystems".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure_4!(
        JSLocale::get_numbering_systems(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetNumberingSystems(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_numbering_systems(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
pub unsafe fn builtin_impl_locale_prototype_get_text_info(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getTextInfo".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure_3!(
        JSLocale::get_text_info(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTextInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_text_info(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
pub unsafe fn builtin_impl_locale_prototype_get_time_zones(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getTimeZones".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure!(
        JSLocale::get_time_zones(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTimeZones(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_time_zones(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
pub unsafe fn builtin_impl_locale_prototype_get_week_info(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getWeekInfo".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    return_result_or_failure_3!(
        JSLocale::get_week_info(isolate, DirectHandle::<JSLocale>::from_handle(locale)),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetWeekInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_week_info(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
pub unsafe fn builtin_impl_relative_time_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.RelativeTimeFormat.supportedLocalesOf".as_ptr(),
            JSRelativeTimeFormat::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_supported_locales_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
pub unsafe fn builtin_impl_relative_time_format_prototype_format(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let relativeTimeFormat be the this value.
    // 2. If Type(relativeTimeFormat) is not Object or relativeTimeFormat does not
    //    have an [[InitializedRelativeTimeFormat]] internal slot whose value is
    //    true, throw a type_error exception.
    if !is_js_relative_time_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.RelativeTimeFormat.prototype.format".as_ptr(),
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
    let format_holder = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSRelativeTimeFormat>,
        JSRelativeTimeFormat,
        UnionHeapNumberBigInt,
    >(args.receiver());
    let value_obj = args.at_or_undefined(isolate, 1);
    let unit_obj = args.at_or_undefined(isolate, 2);
    return_result_or_failure_2!(
        JSRelativeTimeFormat::format(
            isolate,
            value_obj,
            unit_obj,
            DirectHandle::<JSRelativeTimeFormat>::from_handle(format_holder)
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_format(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
pub unsafe fn builtin_impl_relative_time_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let relativeTimeFormat be the this value.
    // 2. If Type(relativeTimeFormat) is not Object or relativeTimeFormat does not
    //    have an [[InitializedRelativeTimeFormat]] internal slot whose value is
    //    true, throw a type_error exception.
    if !is_js_relative_time_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.RelativeTimeFormat.prototype.formatToParts".as_ptr(),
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
    let format_holder = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSRelativeTimeFormat>,
        JSRelativeTimeFormat,
        UnionHeapNumberBigInt,
    >(args.receiver());
    let value_obj = args.at_or_undefined(isolate, 1);
    let unit_obj = args.at_or_undefined(isolate, 2);
    return_result_or_failure_4!(
        JSRelativeTimeFormat::format_to_parts(
            isolate,
            value_obj,
            unit_obj,
            DirectHandle::<JSRelativeTimeFormat>::from_handle(format_holder)
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_format_to_parts(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
pub unsafe fn builtin_impl_locale_prototype_language(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // CHECK_RECEIVER will case locale_holder to JSLocale.
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.language".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::language(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeLanguage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_language(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
pub unsafe fn builtin_impl_locale_prototype_script(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.script".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::script(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeScript(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_script(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
pub unsafe fn builtin_impl_locale_prototype_region(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.region".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::region(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeRegion(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_region(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
pub unsafe fn builtin_impl_locale_prototype_variants(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.variants".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::variants(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeVariants(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_variants(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
pub unsafe fn builtin_impl_locale_prototype_base_name(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.baseName".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSLocale::base_name(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeBaseName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_base_name(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
pub unsafe fn builtin_impl_locale_prototype_calendar(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.calendar".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::calendar(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCalendar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_calendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
pub unsafe fn builtin_impl_locale_prototype_case_first(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.caseFirst".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::case_first(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCaseFirst(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_case_first(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
pub unsafe fn builtin_impl_locale_prototype_collation(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.collation".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::collation(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCollation(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_collation(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
pub unsafe fn builtin_impl_locale_prototype_first_day_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.firstDayOfWeek".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::first_day_of_week(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeFirstDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_first_day_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
pub unsafe fn builtin_impl_locale_prototype_hour_cycle(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.hourCycle".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::hour_cycle(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeHourCycle(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_hour_cycle(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
pub unsafe fn builtin_impl_locale_prototype_numeric(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.numeric".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::numeric(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_numeric(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
pub unsafe fn builtin_impl_locale_prototype_numbering_system(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.numberingSystem".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    JSLocale::numbering_system(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumberingSystem(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_numbering_system(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
pub unsafe fn builtin_impl_locale_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.toString".as_ptr(),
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
    let locale =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSLocale>, JSLocale, UnionHeapNumberBigInt>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSLocale::to_string_isolate(isolate, DirectHandle::<JSLocale>::from_handle(locale)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.constructor
pub unsafe fn builtin_impl_relative_time_format_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSRelativeTimeFormat>(
        args,
        isolate,
        UseCounterFeature::RelativeTimeFormat,
        c"Intl.RelativeTimeFormat".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.resolvedOptions
pub unsafe fn builtin_impl_relative_time_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_relative_time_format(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.RelativeTimeFormat.prototype.resolvedOptions".as_ptr(),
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
    let format_holder = cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<JSRelativeTimeFormat>,
        JSRelativeTimeFormat,
        UnionHeapNumberBigInt,
    >(args.receiver());
    TaggedObject::from_tagged_impl(
        JSRelativeTimeFormat::resolved_options(
            isolate,
            DirectHandle::<JSRelativeTimeFormat>::from_handle(format_holder),
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.resolvedOptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn is_fast_locale(maybe_locale: TaggedObject) -> bool {
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    if !is_seq_one_byte_string(maybe_locale) {
        return false;
    }
    let locale = cast::<TaggedObject, Tagged<SeqOneByteString>, SeqOneByteString, Object>(maybe_locale);
    let chars = SeqOneByteString::get_chars(locale.arrow(), no_gc);
    if String::length(locale.arrow() as *const String) < 2
        || isalpha(*chars.add(0) as i32) == 0
        || isalpha(*chars.add(1) as i32) == 0
    {
        return false;
    }
    if String::length(locale.arrow() as *const String) != 2
        && (String::length(locale.arrow() as *const String) != 5
            || *chars.add(2) != b'-'
            || isalpha(*chars.add(3) as i32) == 0
            || isalpha(*chars.add(4) as i32) == 0)
    {
        return false;
    }
    let first = (*chars.add(0) | 0x20) as i8;
    let second = (*chars.add(1) | 0x20) as i8;
    let mut language: [i8; 2] = [first, second];
    !Intl::locale_requires_special_case_mapping(basic_string_view::<i8, CharTraitsI8>::with_s(
        &raw mut language as *const i8,
        arraysize!(language),
    ))
}

/// https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
pub unsafe fn builtin_impl_string_prototype_to_locale_upper_case(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_locale = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if is_null_or_undefined(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.toLocaleUpperCase".as_ptr(),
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
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle(&raw mut string) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let can_use_fast_path: bool = if is_undefined_object(maybe_locale.deref_object()) {
        !Isolate::default_locale_may_require_special_case_mapping(isolate)
    } else {
        is_fast_locale(maybe_locale.deref_object())
    };
    if can_use_fast_path {
        string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        return_result_or_failure_2!(Intl::convert_to_upper(isolate, string), isolate);
    } else {
        return_result_or_failure_2!(Intl::string_locale_convert_case(isolate, string, true, maybe_locale), isolate);
    }
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToLocaleUpperCase(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_to_locale_upper_case(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules
pub unsafe fn builtin_impl_plural_rules_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSPluralRules>(
        args,
        isolate,
        UseCounterFeature::PluralRules,
        c"Intl.PluralRules".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn PluralRulesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
pub unsafe fn builtin_impl_plural_rules_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_plural_rules(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.PluralRules.prototype.resolvedOptions".as_ptr(),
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
    let plural_rules_holder =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSPluralRules>, JSPluralRules, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    TaggedObject::from_tagged_impl(
        JSPluralRules::resolved_options(isolate, DirectHandle::<JSPluralRules>::from_handle(plural_rules_holder))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_prototype_resolved_options(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
pub unsafe fn builtin_impl_plural_rules_prototype_select(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. 1. Let pr be the this value.
    // 2. Perform ? RequireInternalSlot(pr, [[InitializedPluralRules]]).
    if !is_js_plural_rules(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.PluralRules.prototype.select".as_ptr(),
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
    let plural_rules = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSPluralRules>, JSPluralRules, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    // 3. Let n be ? ToNumber(value).
    let mut number = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(
        &raw mut number,
        Object::to_number_object_direct_handle(isolate, number),
        isolate
    );
    let number_double = Object::number_value_object(number.deref_object());
    // 4. Return ! ResolvePlural(pr, n).
    return_result_or_failure_2!(
        JSPluralRules::resolve_plural(isolate, DirectHandle::<JSPluralRules>::from_handle(plural_rules), number_double),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelect(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_prototype_select(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
pub unsafe fn builtin_impl_plural_rules_prototype_select_range(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let pr be the this value.
    // 2. Perform ? RequireInternalSlot(pr, [[InitializedPluralRules]]).
    if !is_js_plural_rules(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.PluralRules.prototype.selectRange".as_ptr(),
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
    let plural_rules = cast::<Handle<UnionHeapNumberBigInt>, Handle<JSPluralRules>, JSPluralRules, UnionHeapNumberBigInt>(
        args.receiver(),
    );
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    let start = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let end = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_object_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    FactoryBase::<Factory>::start_range_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    start,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_undefined_object(end.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_object_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    FactoryBase::<Factory>::end_range_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    end,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let x be ? ToNumber(start).
    let mut x = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(&raw mut x, Object::to_number_object_direct_handle(isolate, start), isolate);
    // 5. Let y be ? ToNumber(end).
    let mut y = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(&raw mut y, Object::to_number_object_direct_handle(isolate, end), isolate);
    // 6. Return ! ResolvePluralRange(pr, x, y).
    if is_nan(x.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle_object(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    FactoryBase::<Factory>::start_range_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    x,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if is_nan(y.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle_object(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    FactoryBase::<Factory>::end_range_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    y,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    return_result_or_failure_2!(
        JSPluralRules::resolve_plural_range(
            isolate,
            DirectHandle::<JSPluralRules>::from_handle(plural_rules),
            Object::number_value_object(x.deref_object()),
            Object::number_value_object(y.deref_object())
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelectRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_prototype_select_range(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
pub unsafe fn builtin_impl_plural_rules_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.PluralRules.supportedLocalesOf".as_ptr(),
            JSPluralRules::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_supported_locales_of(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.collator
    pub unsafe fn CollatorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Collator);
    call_or_construct_constructor_js_collator(args, isolate, c"Intl.Collator".as_ptr())
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
    pub unsafe fn CollatorPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_collator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Collator.prototype.resolvedOptions".as_ptr(),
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
    let collator_holder =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSCollator>, JSCollator, UnionHeapNumberBigInt>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSCollator::resolved_options(isolate, DirectHandle::<JSCollator>::from_handle(collator_holder))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.supportedlocalesof
    pub unsafe fn CollatorSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.Collator.supportedLocalesOf".as_ptr(),
            JSCollator::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
    pub unsafe fn CollatorPrototypeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_prototype_compare(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_prototype_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.Collator.prototype.compare".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let collator be this value.
    // 2. If Type(collator) is not Object, throw a TypeError exception.
    // 3. If collator does not have an [[InitializedCollator]] internal slot,
    // throw a type_error exception.
    if !is_js_collator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let collator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSCollator>, JSCollator, UnionHeapNumberBigInt>(args.receiver());
    // 4. If collator.[[BoundCompare]] is undefined, then
    let bound_compare = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSCollator::bound_compare(collator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_compare.deref_object()) {
        // 5. Return collator.[[BoundCompare]].
        return bound_compare.deref_object();
    }
    let new_bound_compare_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_handle_js_collator(collator),
        builtin::CollatorInternalCompare,
        2,
    );
    // 4.c. Set collator.[[BoundCompare]] to F.
    JSCollator::set_bound_compare(
        collator.arrow().arrow(),
        TaggedUndefinedUnionJSFunction::from_tagged::<JSFunction>(new_bound_compare_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 5. Return collator.[[BoundCompare]].
    TaggedObject::from_tagged_impl(new_bound_compare_function.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-collator-compare-functions
    pub unsafe fn CollatorInternalCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-collator-compare-functions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_internal_compare(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_internal_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    // 1. Let collator be F.[[Collator]].
    // 2. Assert: Type(collator) is Object and collator has an
    // [[InitializedCollator]] internal slot.
    let collator = DirectHandle::<JSCollator>::with_object(
        cast::<TaggedObject, Tagged<JSCollator>, JSCollator, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    // 3. If x is not provided, let x be undefined.
    let x = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    // 4. If y is not provided, let y be undefined.
    let y = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    // 5. Let X be ? ToString(x).
    let mut string_x = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(&raw mut string_x, Object::to_string_object_direct_handle(isolate, x), isolate);
    // 6. Let Y be ? ToString(y).
    let mut string_y = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(&raw mut string_y, Object::to_string_object_direct_handle(isolate, y), isolate);
    // 7. Return CompareStrings(collator, X, Y).
    rt::scoped!(
        ManagedPtr<Collator>,
        icu_collator = Managed::<Collator>::ptr::<{ ICU_COLLATOR_TAG }>(
            JSCollator::icu_collator(collator.arrow().arrow().arrow()).arrow()
        )
    );
    rt::check!(
        !ManagedPtr::<Collator>::eq(&raw const icu_collator, std::ptr::null_mut::<rt::c_void>()),
        v8_fatal,
        c"(icu_collator) != nullptr"
    );
    let result = Intl::compare_strings(
        isolate,
        ManagedPtr::<Collator>::deref(&raw mut icu_collator),
        string_x,
        string_y,
        CompareStringsOptions::None,
    );
    // See StringPrototypeLocaleCompareIntl: the inline fast path relies on
    // ICU's UCollationResult enum range {-1, 0, 1}.
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

/// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
pub unsafe fn builtin_impl_segment_iterator_prototype_next(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"%SegmentIterator.prototype%.next".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segment_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let segment_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSSegmentIterator>, JSSegmentIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let mut result = DirectHandle::<JSReceiver>::new();
    if !JSSegmentIterator::next(isolate, DirectHandle::<JSSegmentIterator>::from_handle(segment_iterator))
        .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn SegmentIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segment_iterator_prototype_next(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter
pub unsafe fn builtin_impl_segmenter_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSSegmenter>(args, isolate, UseCounterFeature::Segmenter, c"Intl.Segmenter".as_ptr())
}

impl CppBuiltin {
    pub unsafe fn SegmenterConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
pub unsafe fn builtin_impl_segmenter_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        Intl::supported_locales_of(
            isolate,
            c"Intl.Segmenter.supportedLocalesOf".as_ptr(),
            JSSegmenter::get_available_locales(),
            locales,
            options
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn SegmenterSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_supported_locales_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
pub unsafe fn builtin_impl_segmenter_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segmenter(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Segmenter.prototype.resolvedOptions".as_ptr(),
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
    let segmenter =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSSegmenter>, JSSegmenter, UnionHeapNumberBigInt>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSSegmenter::resolved_options(isolate, DirectHandle::<JSSegmenter>::from_handle(segmenter)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_prototype_resolved_options(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
pub unsafe fn builtin_impl_segmenter_prototype_segment(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segmenter(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Segmenter.prototype.segment".as_ptr(),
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
    let segmenter =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSSegmenter>, JSSegmenter, UnionHeapNumberBigInt>(args.receiver());
    let input_text = args.at_or_undefined(isolate, 1);
    // 3. Let string be ? ToString(string).
    let mut string = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        &raw mut string,
        Object::to_string_object_handle(isolate, input_text),
        isolate
    );
    // 4. Return ? CreateSegmentsObject(segmenter, string).
    let mut result = DirectHandle::<JSSegments>::new();
    if !JSSegments::create(isolate, DirectHandle::<JSSegmenter>::from_handle(segmenter), string).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_prototype_segment(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
pub unsafe fn builtin_impl_segments_prototype_containing(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"%Segments.prototype%.containing".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segments(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let segments =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSSegments>, JSSegments, UnionHeapNumberBigInt>(args.receiver());
    let index = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    // 6. Let n be ? ToInteger(index).
    let mut n = 0.0f64;
    assign_return_failure_on_exception_4!(&raw mut n, Object::integer_value_direct_handle(isolate, index), isolate);
    return_result_or_failure!(
        JSSegments::containing(isolate, DirectHandle::<JSSegments>::from_handle(segments), n),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeContaining(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segments_prototype_containing(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
pub unsafe fn builtin_impl_segments_prototype_iterator(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let method_name: *const i8 = c"%SegmentIsPrototype%[@@iterator]".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segments(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let segments =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSSegments>, JSSegments, UnionHeapNumberBigInt>(args.receiver());
    rt::scoped!(
        CppGCManagedPtr<IcuBreakIteratorWithText>,
        iterator_with_text = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
            { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
        >(JSSegments::icu_iterator_with_text(segments.arrow().arrow()).arrow())
    );
    let mut result = DirectHandle::<JSSegmentIterator>::new();
    if !JSSegmentIterator::create(
        isolate,
        direct_handle_tagged::<Tagged<String>, String>(JSSegments::raw_string(segments.arrow().arrow()), isolate),
        IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(
            &raw mut iterator_with_text,
        )),
        JSSegments::granularity(segments.arrow().arrow()),
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeIterator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segments_prototype_iterator(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    call_or_construct_constructor_jsv8_break_iterator(args, isolate, c"Intl.v8BreakIterator".as_ptr())
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.v8BreakIterator.prototype.resolvedOptions".as_ptr(),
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
    let break_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSV8BreakIterator>, JSV8BreakIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    TaggedObject::from_tagged_impl(
        JSV8BreakIterator::resolved_options(isolate, DirectHandle::<JSV8BreakIterator>::from_handle(break_iterator))
            .deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_adopt_text(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.adoptText".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSV8BreakIterator>, JSV8BreakIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let bound_adopt_text = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_adopt_text(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_adopt_text.deref_object()) {
        return bound_adopt_text.deref_object();
    }
    let new_bound_adopt_text_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalAdoptText,
        1,
    );
    JSV8BreakIterator::set_bound_adopt_text(
        break_iterator.arrow().arrow(),
        TaggedUndefinedUnionJSFunction::from_tagged::<JSFunction>(new_bound_adopt_text_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(new_bound_adopt_text_function.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeAdoptText(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_adopt_text(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_adopt_text(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::with_object(
        cast::<TaggedObject, Tagged<JSV8BreakIterator>, JSV8BreakIterator, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    let input_text = args.at_or_undefined(isolate, 1);
    let mut text = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(&raw mut text, Object::to_string_object_handle(isolate, input_text), isolate);
    JSV8BreakIterator::adopt_text(isolate, break_iterator, text);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalAdoptText(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_adopt_text(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_first(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.first".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSV8BreakIterator>, JSV8BreakIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let bound_first = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_first(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_first.deref_object()) {
        return bound_first.deref_object();
    }
    let new_bound_first_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalFirst,
        0,
    );
    JSV8BreakIterator::set_bound_first(
        break_iterator.arrow().arrow(),
        TaggedUndefinedUnionJSFunction::from_tagged::<JSFunction>(new_bound_first_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(new_bound_first_function.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeFirst(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_first(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_first(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::with_object(
        cast::<TaggedObject, Tagged<JSV8BreakIterator>, JSV8BreakIterator, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    JSV8BreakIterator::first(isolate, break_iterator).deref_object()
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalFirst(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_first(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_next(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.next".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSV8BreakIterator>, JSV8BreakIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let bound_next = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_next(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_next.deref_object()) {
        return bound_next.deref_object();
    }
    let new_bound_next_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalNext,
        0,
    );
    JSV8BreakIterator::set_bound_next(
        break_iterator.arrow().arrow(),
        TaggedUndefinedUnionJSFunction::from_tagged::<JSFunction>(new_bound_next_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(new_bound_next_function.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_next(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_next(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::with_object(
        cast::<TaggedObject, Tagged<JSV8BreakIterator>, JSV8BreakIterator, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    JSV8BreakIterator::next(isolate, break_iterator).deref_object()
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_next(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_current(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.current".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSV8BreakIterator>, JSV8BreakIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let bound_current = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_current(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_current.deref_object()) {
        return bound_current.deref_object();
    }
    let new_bound_current_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalCurrent,
        0,
    );
    JSV8BreakIterator::set_bound_current(
        break_iterator.arrow().arrow(),
        TaggedUndefinedUnionJSFunction::from_tagged::<JSFunction>(new_bound_current_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(new_bound_current_function.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeCurrent(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_current(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_current(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::with_object(
        cast::<TaggedObject, Tagged<JSV8BreakIterator>, JSV8BreakIterator, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    JSV8BreakIterator::current(isolate, break_iterator).deref_object()
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalCurrent(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_current(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_break_type(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.breakType".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_3().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_js_any(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator =
        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSV8BreakIterator>, JSV8BreakIterator, UnionHeapNumberBigInt>(
            args.receiver(),
        );
    let bound_break_type = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_break_type(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_break_type.deref_object()) {
        return bound_break_type.deref_object();
    }
    let new_bound_break_type_function = create_bound_function(
        isolate,
        DirectHandle::<JSObject>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalBreakType,
        0,
    );
    JSV8BreakIterator::set_bound_break_type(
        break_iterator.arrow().arrow(),
        TaggedUndefinedUnionJSFunction::from_tagged::<JSFunction>(new_bound_break_type_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(new_bound_break_type_function.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeBreakType(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_break_type(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_break_type(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::with_object(
        cast::<TaggedObject, Tagged<JSV8BreakIterator>, JSV8BreakIterator, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    TaggedObject::from_tagged_impl(JSV8BreakIterator::break_type(isolate, break_iterator).base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalBreakType(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_break_type(args, isolate).base.ptr()
    }
}
