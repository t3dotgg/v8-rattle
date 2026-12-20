// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe;
use crate::include::v8_internal::ICU_COLLATOR_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, just};
use crate::lib::ctype::isalpha;
use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ADAPT, AllocationType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, assign_return_failure_on_exception_4, maybe_return, return_result_or_failure,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_object::{
    HeapObject, is_js_collator, is_js_date_time_format, is_js_date_time_format_heap_object, is_js_display_names,
    is_js_duration_format, is_js_list_format, is_js_locale, is_js_number_format, is_js_object, is_js_plural_rules,
    is_js_receiver, is_js_relative_time_format, is_js_segment_iterator, is_js_segmenter, is_js_segments,
    is_jsv8_break_iterator, is_seq_one_byte_string, is_string,
};
use crate::src::objects::intl_objects::{
    CompareStringsOptions, IcuBreakIteratorWithText, Intl, bound_function_context_slot,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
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
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, SeqOneByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, Number};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_js_function};

/// https://tc39.es/ecma262/#sec-string.prototype.touppercase
pub unsafe fn builtin_impl_string_prototype_to_upper_case_intl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if is_null_or_undefined(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.toUpperCase".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_js_any::<_, MaybeHandle<String>, _, Handle<Object>>(isolate, args.receiver())
        .to_direct_handle(&raw mut string)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    return_result_or_failure!(isolate, Intl::convert_to_upper(isolate, string), String);
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToUpperCaseIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.touppercase
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if is_null_or_undefined(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.normalize".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_js_any::<_, MaybeHandle<String>, _, Handle<Object>>(isolate, args.receiver())
        .to_direct_handle(&raw mut string)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let form_input = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure!(isolate, Intl::normalize(isolate, string, form_input), String);
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeNormalizeIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.normalize
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if is_null_or_undefined(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        *BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD.p(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let mut str1 = DirectHandle::<String>::new();
    if !Object::to_string_js_any::<_, MaybeHandle<String>, _, Handle<Object>>(isolate, args.receiver())
        .to_direct_handle(&raw mut str1)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut str2 = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut str2,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, args.at_or_undefined(isolate, 1))
    );
    let mut result = Intl::string_locale_compare(
        isolate,
        str1,
        str2,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        *BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD.p(),
    );
    if !result.base.base.base.base.base.has_value() {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // The localeCompare inline fast path (StringLocaleCompareIntlOp) types
    // the result as kMinusOneOrZeroOrOne; keep this in sync with ICU's
    // UCollationResult enum.
    // DCHECK(result.value() == -1 || result.value() == 0 || result.value() == 1);
    TaggedObject::from_tagged_impl(Smi::from_int(*optional::value_mut(&raw mut result)).base)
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.v8BreakIterator.supportedLocalesOf".as_ptr(),
            JSV8BreakIterator::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.NumberFormat.supportedLocalesOf".as_ptr(),
            JSNumberFormat::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    pub unsafe fn NumberFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_number_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let number_format = cast::<JSNumberFormat, JSAny, _, Handle<JSNumberFormat>>(args.receiver());
    let x: Handle<Object> = if args.length() >= 2 {
        args.at::<Object>(1)
    } else {
        Handle::<Object>::from_handle(FactoryBase::<Factory>::nan_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    };
    return_result_or_failure!(
        isolate,
        JSNumberFormat::format_to_parts(isolate, DirectHandle::from_handle(number_format), x),
        JSArray
    );
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_receiver(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let format_holder = cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(args.receiver());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut date_time_format = DirectHandle::<JSDateTimeFormat>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut date_time_format,
        JSDateTimeFormat::unwrap_date_time_format(isolate, format_holder)
    );
    return_result_or_failure!(isolate, JSDateTimeFormat::resolved_options(isolate, date_time_format), JSObject);
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
    pub unsafe fn DateTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.DateTimeFormat.supportedLocalesOf".as_ptr(),
            JSDateTimeFormat::get_available_locales(),
            locales,
            options
        ),
        JSObject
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let date_format_holder = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    let factory = Isolate::factory(isolate);
    if !is_js_date_time_format_heap_object(date_format_holder.deref().base) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_js_object_handle(
                MessageTemplate::IncompatibleMethodReceiver,
                FactoryBase::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    method_name,
                    AllocationType::Young
                ),
                date_format_holder
            )
        );
    }
    let dtf = cast::<JSDateTimeFormat, JSObject, _, Handle<JSDateTimeFormat>>(date_format_holder);
    let x = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure!(
        isolate,
        JSDateTimeFormat::format_to_parts(isolate, DirectHandle::from_handle(dtf), x, false, method_name),
        JSArray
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
    if !is_js_date_time_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let dtf = cast::<JSDateTimeFormat, JSAny, _, Handle<JSDateTimeFormat>>(args.receiver());
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let end_date = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start_date.deref_object()) || is_undefined_object(end_date.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidTimeValue));
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    return_result_or_failure!(
        isolate,
        JSDateTimeFormat::format_range_to_parts(
            isolate,
            DirectHandle::from_handle(dtf),
            start_date,
            end_date,
            method_name
        ),
        JSArray
    );
}

pub unsafe fn date_time_format_range_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !is_js_date_time_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let dtf = cast::<JSDateTimeFormat, JSAny, _, Handle<JSDateTimeFormat>>(args.receiver());
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let end_date = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start_date.deref_object()) || is_undefined_object(end_date.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidTimeValue));
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    return_result_or_failure!(
        isolate,
        JSDateTimeFormat::format_range(isolate, DirectHandle::from_handle(dtf), start_date, end_date, method_name),
        String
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let native_context = DirectHandle::with_object(Context::native_context(Isolate::context(isolate).arrow()), isolate);
    let context =
        Factory::new_builtin_context(Isolate::factory(isolate), native_context, bound_function_context_slot::LENGTH);
    Context::set_no_cell(
        context.arrow().arrow().arrow(),
        bound_function_context_slot::BOUND_FUNCTION,
        TaggedObject::from_tagged_impl(object.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let info = DirectHandle::from_handle(Factory::new_shared_function_info_for_builtin(
        Isolate::factory(isolate),
        MaybeDirectHandle::from_handle(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        builtin,
        len,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    {
        rt::local!(t = JSFunctionBuilder::construct(isolate, info, context));
        DirectHandle::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(
            t,
            DirectHandle::from_handle(Isolate::function_without_prototype_map(isolate)),
        )))
    }
}

/// Common code shared between DateTimeFormatConstructor and
/// NumberFormatConstructor
pub unsafe fn legacy_format_constructor<T: Copy>(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: UseCounterFeature,
    constructor: DirectHandle<JSAny>,
    method_name: *const i8,
) -> TaggedObject
where
    T: MakeWithInputOptions,
    DirectHandle<JSAny>: New<T>,
{
    Isolate::count_usage(isolate, feature);
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be new_target.
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        DirectHandle::<JSReceiver>::from_handle_js_function(args.target())
    } else {
        DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle<JSReceiver>>(args.new_target()))
    };
    // [[Construct]]
    let target = DirectHandle::from_handle(args.target());
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = DirectHandle::<Map>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target)
    );
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = DirectHandle::<T>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception!(
        isolate,
        &raw mut format,
        <T as MakeWithInputOptions>::make(isolate, map, locales, options, method_name)
    );
    // 4. Let this be the this value.
    if is_undefined(args.new_target().deref_heap_object()) {
        let receiver = DirectHandle::from_handle(args.receiver());
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle::<Object>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_failure_on_exception_2!(
            isolate,
            &raw mut ordinary_has_instance_obj,
            Object::ordinary_has_instance(isolate, constructor, receiver)
        );
        if Object::boolean_value(ordinary_has_instance_obj.deref_object(), isolate) {
            if !is_js_receiver(receiver.deref_2().base) {
                throw_new_error_return_failure!(
                    isolate,
                    new_type_error_with_2_args_js_any_direct_handle_string(
                        MessageTemplate::IncompatibleMethodReceiver,
                        FactoryBase::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            method_name,
                            AllocationType::Young
                        ),
                        receiver
                    )
                );
            }
            let rec = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(receiver);
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut desc, <DirectHandle<JSAny> as New<T>>::new(format));
            PropertyDescriptor::set_writable(&raw mut desc, false);
            PropertyDescriptor::set_enumerable(&raw mut desc, false);
            PropertyDescriptor::set_configurable(&raw mut desc, false);
            let success = JSReceiver::define_own_property(
                isolate,
                rec,
                DirectHandle::from_handle_symbol(FactoryBase::intl_fallback_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                &raw mut desc,
                just(ShouldThrow::ThrowOnError),
            );
            maybe_return!(
                success,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
            );
            check!(Maybe::from_just(&raw const success), c"success.FromJust()");
            // b. b. Return this.
            return receiver.deref_2().base;
        }
    }
    // 6. Return format.
    TaggedObject::from_tagged_impl(format.deref().base.base)
}

pub trait New<S>: Sized {
    unsafe fn new(handle: DirectHandle<S>) -> Self;
}

pub trait MakeWithInputOptions: Sized {
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self>;
}

/// Common code shared by ListFormat, RelativeTimeFormat, PluralRules, and
/// Segmenter
pub unsafe fn disallow_call_constructor<T: Copy>(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: UseCounterFeature,
    method_name: *const i8,
) -> TaggedObject
where
    T: Make,
{
    Isolate::count_usage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::ConstructorNotFunction,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    AllocationType::Young
                )
            )
        );
    }
    // [[Construct]]
    let target = DirectHandle::from_handle(args.target());
    let new_target =
        DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle<JSReceiver>>(args.new_target()));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target)
    );
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<T>::new();
    if !<T as Make>::make(isolate, map, locales, options, method_name).to(&raw mut result) {
        // DCHECK(__isolate__->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // DCHECK(!__isolate__->has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub trait Make: Sized {
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self>;
}

/// Common code shared by Collator and V8BreakIterator
pub unsafe fn call_or_construct_constructor<T_2: Copy, T: Copy, U: Copy>(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject
where
    T: v8_maybe::New + Deref<Tagged<T_2>>,
    T_2: Make_2<U>,
    U: To<T, T_2>,
{
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        DirectHandle::<JSReceiver>::from_handle_js_function(args.target())
    } else {
        DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle<JSReceiver>>(args.new_target()))
    };
    // [[Construct]]
    let target = DirectHandle::from_handle(args.target());
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target)
    );
    let mut result = <T as v8_maybe::New>::new();
    if !<U as To<T, T_2>>::to(<T_2 as Make_2<U>>::make(isolate, map, locales, options, method_name), &raw mut result) {
        // DCHECK(__isolate__->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // DCHECK(!__isolate__->has_exception());
    return TaggedObject::from_tagged_impl(<T as Deref<Tagged<T_2>>>::deref(result).base.base);
}

pub trait Deref<T>: Sized {
    unsafe fn deref(this: Self) -> T;
}

pub trait To<T, S>: Sized {
    unsafe fn to(this: Self, out: *mut T) -> bool;
}

pub trait Make_2<T>: Sized {
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> T;
}

impl CppBuiltin {
    // Intl.DisplayNames

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn DisplayNamesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Intl.DisplayNames

        // https://tc39.es/ecma402/#sec-Intl.DisplayNames
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_display_names(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let holder = cast::<JSDisplayNames, JSAny, _, Handle<JSDisplayNames>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSDisplayNames::resolved_options(isolate, DirectHandle::from_handle(holder)).deref().base.base,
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.DisplayNames.supportedLocalesOf".as_ptr(),
            JSDisplayNames::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn DisplayNamesPrototypeOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_prototype_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_display_names_prototype_of(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_display_names(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let holder = cast::<JSDisplayNames, JSAny, _, Handle<JSDisplayNames>>(args.receiver());
    let code_obj = args.at_or_undefined(isolate, 1);
    return_result_or_failure!(isolate, JSDisplayNames::of(isolate, DirectHandle::from_handle(holder), code_obj));
}

impl CppBuiltin {
    //
    // Intl.DurationFormat

    /// https://tc39.es/ecma402/#sec-intl-durationformat-constructor
    pub unsafe fn DurationFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.DurationFormat
        //

        // https://tc39.es/ecma402/#sec-intl-durationformat-constructor
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let holder = cast::<JSDurationFormat, JSAny, _, Handle<JSDurationFormat>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSDurationFormat::resolved_options(isolate, DirectHandle::from_handle(holder)).deref().base.base,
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.DurationFormat.supportedLocalesOf".as_ptr(),
            JSDurationFormat::get_available_locales(),
            locales,
            options
        ),
        JSObject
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_format(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_format(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let holder = cast::<JSDurationFormat, JSAny, _, Handle<JSDurationFormat>>(args.receiver());
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure!(
        isolate,
        JSDurationFormat::format(isolate, DirectHandle::from_handle(holder), DirectHandle::from_handle(value)),
        String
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_format_to_parts(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let holder = cast::<JSDurationFormat, JSAny, _, Handle<JSDurationFormat>>(args.receiver());
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure!(
        isolate,
        JSDurationFormat::format_to_parts(isolate, DirectHandle::from_handle(holder), DirectHandle::from_handle(value)),
        JSArray
    );
}

//
// Intl.NumberFormat

//
// Intl.NumberFormat

/// https://tc39.es/ecma402/#sec-intl.numberformat
pub unsafe fn builtin_impl_number_format_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    legacy_format_constructor::<JSNumberFormat>(
        args,
        isolate,
        UseCounterFeature::NumberFormat,
        DirectHandle::from_handle_js_function(Isolate::intl_number_format_function(isolate)),
        c"Intl.NumberFormat".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn NumberFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.NumberFormat
        //

        // https://tc39.es/ecma402/#sec-intl.numberformat
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_receiver(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let number_format_holder = cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(args.receiver());
    // 3. Let nf be ? UnwrapNumberFormat(nf)
    let mut number_format = DirectHandle::<JSNumberFormat>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut number_format,
        JSNumberFormat::unwrap_number_format(isolate, DirectHandle::from_handle(number_format_holder))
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_receiver(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(args.receiver());
    // 3. Let nf be ? UnwrapNumberFormat(nf).
    let mut number_format = DirectHandle::<JSNumberFormat>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut number_format,
        JSNumberFormat::unwrap_number_format(isolate, DirectHandle::from_handle(receiver))
    );
    let bound_format = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSNumberFormat::bound_format(number_format.arrow().arrow().arrow()).base.base),
        isolate,
    );
    // 4. If nf.[[BoundFormat]] is undefined, then
    if !is_undefined_object(bound_format.deref_object()) {
        rt::dcheck!(is_js_function(bound_format.deref_object()));
        // 5. Return nf.[[BoundFormat]].
        return bound_format.deref_object();
    }
    let new_bound_format_function = create_bound_function(
        isolate,
        DirectHandle::from_direct_handle_js_number_format(number_format),
        builtin::NumberFormatInternalFormatNumber,
        1,
    );
    // 4. c. Set nf.[[BoundFormat]] to F.
    JSNumberFormat::set_bound_format(
        number_format.arrow().arrow().arrow(),
        TaggedUnion::from_tagged(new_bound_format_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    // 1. Let nf be F.[[NumberFormat]].
    // 2. Assert: Type(nf) is Object and nf has an
    //    [[InitializedNumberFormat]] internal slot.
    let number_format = DirectHandle::with_object(
        cast::<JSNumberFormat, Object, _, Tagged<JSNumberFormat>>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    // 3. If value is not provided, let value be undefined.
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure!(isolate, JSNumberFormat::number_format_function(isolate, number_format, value), String);
}

impl CppBuiltin {
    pub unsafe fn NumberFormatInternalFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-number-format-functions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_number_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let nf = cast::<JSNumberFormat, JSAny, _, Handle<JSNumberFormat>>(args.receiver());
    let start = args.at_or_undefined(isolate, 1);
    let end = args.at_or_undefined(isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if is_undefined_object(start.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                Factory::new_string_from_static_chars(factory, rt::literal(b"start\0"), AllocationType::Young),
                start
            )
        );
    }
    if is_undefined_object(end.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                Factory::new_string_from_static_chars(factory, rt::literal(b"end\0"), AllocationType::Young),
                end
            )
        );
    }
    return_result_or_failure!(
        isolate,
        JSNumberFormat::format_numeric_range_to_parts(isolate, DirectHandle::from_handle(nf), start, end),
        JSArray
    );
}

pub unsafe fn number_format_range_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> TaggedObject {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !is_js_number_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let nf = cast::<JSNumberFormat, JSAny, _, Handle<JSNumberFormat>>(args.receiver());
    let start = args.at_or_undefined(isolate, 1);
    let end = args.at_or_undefined(isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if is_undefined_object(start.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                Factory::new_string_from_static_chars(factory, rt::literal(b"start\0"), AllocationType::Young),
                start
            )
        );
    }
    if is_undefined_object(end.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                Factory::new_string_from_static_chars(factory, rt::literal(b"end\0"), AllocationType::Young),
                end
            )
        );
    }
    return_result_or_failure!(
        isolate,
        JSNumberFormat::format_numeric_range(isolate, DirectHandle::from_handle(nf), start, end),
        String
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_range_to_parts(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat
    pub unsafe fn DateTimeFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        DirectHandle::from_handle_js_function(Isolate::intl_date_time_format_function(isolate)),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_receiver(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(args.receiver());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut format = DirectHandle::<JSDateTimeFormat>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut format,
        JSDateTimeFormat::unwrap_date_time_format(isolate, receiver)
    );
    let bound_format = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSDateTimeFormat::bound_format(format.arrow().arrow().arrow()).base.base),
        isolate,
    );
    // 4. If dtf.[[BoundFormat]] is undefined, then
    if !is_undefined_object(bound_format.deref_object()) {
        rt::dcheck!(is_js_function(bound_format.deref_object()));
        // 5. Return dtf.[[BoundFormat]].
        return bound_format.deref_object();
    }
    let new_bound_format_function = create_bound_function(
        isolate,
        DirectHandle::from_direct_handle_js_date_time_format(format),
        builtin::DateTimeFormatInternalFormat,
        1,
    );
    // 4.c. Set dtf.[[BoundFormat]] to F.
    JSDateTimeFormat::set_bound_format(
        format.arrow().arrow().arrow(),
        TaggedUnion::from_tagged(new_bound_format_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_internal_format(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_internal_format(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    // 1. Let dtf be F.[[DateTimeFormat]].
    // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
    // internal slot.
    let date_format_holder = DirectHandle::with_object(
        cast::<JSDateTimeFormat, Object, _, Tagged<JSDateTimeFormat>>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    let date = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure!(
        isolate,
        JSDateTimeFormat::date_time_format(isolate, date_format_holder, date, c"DateTime Format Functions".as_ptr()),
        String
    );
}

/// https://tc39.es/ecma402/#sec-intl.getcanonicallocales
pub unsafe fn builtin_impl_intl_get_canonical_locales(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure!(isolate, Intl::get_canonical_locales(isolate, locales), JSArray);
}

impl CppBuiltin {
    pub unsafe fn IntlGetCanonicalLocales(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.getcanonicallocales
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_intl_get_canonical_locales(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.supportedvaluesof
pub unsafe fn builtin_impl_intl_supported_values_of(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure!(isolate, Intl::supported_values_of(isolate, locales), JSArray);
}

impl CppBuiltin {
    pub unsafe fn IntlSupportedValuesOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.supportedvaluesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_list_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let format_holder = cast::<JSListFormat, JSAny, _, Handle<JSListFormat>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSListFormat::resolved_options(isolate, DirectHandle::from_handle(format_holder)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn ListFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.listformat.prototype.resolvedoptions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.ListFormat.supportedLocalesOf".as_ptr(),
            JSListFormat::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    pub unsafe fn ListFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_supported_locales_of(args, isolate).base.ptr()
    }
}

//
// Intl.Locale implementation

//
// Intl.Locale implementation

/// https://tc39.es/ecma402/#sec-intl-locale-constructor
pub unsafe fn builtin_impl_locale_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Locale);
    let method_name: *const i8 = c"Intl.Locale".as_ptr();
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::ConstructorNotFunction,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    AllocationType::Young
                )
            )
        );
    }
    // [[Construct]]
    let target = DirectHandle::from_handle(args.target());
    let new_target =
        DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle<JSReceiver>>(args.new_target()));
    let tag = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    // 6. Let locale be ? OrdinaryCreateFromConstructor(NewTarget,
    // %LocalePrototype%, internalSlotsList).
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut map,
        JSFunction::get_derived_map(isolate, target, new_target)
    );
    // 7. If Type(tag) is not String or Object, throw a TypeError exception.
    if !is_string(tag.deref_object()) && !is_js_receiver(tag.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::LocaleNotEmpty));
    }
    let mut locale_string = DirectHandle::<String>::new();
    // 8. If Type(tag) is Object and tag has an [[InitializedLocale]] internal
    // slot, then
    if is_js_locale(tag.deref_object()) {
        // a. Let tag be tag.[[Locale]].
        locale_string = JSLocale::to_string_isolate(isolate, cast::<JSLocale, Object, _, _>(tag));
    } else {
        // 9. Else,
        // a. Let tag be ? ToString(tag).
        assign_return_failure_on_exception!(
            isolate,
            &raw mut locale_string,
            Object::to_string::<_, MaybeDirectHandle<String>, DirectHandle<String>>(isolate, tag)
        );
    }
    // 10. Set options to ? CoerceOptionsToObject(options).
    let mut options_object = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut options_object,
        coerce_options_to_object(isolate, options, method_name)
    );
    return_result_or_failure!(isolate, JSLocale::make(isolate, map, locale_string, options_object), JSLocale);
}

impl CppBuiltin {
    pub unsafe fn LocaleConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.Locale implementation
        //

        // https://tc39.es/ecma402/#sec-intl-locale-constructor
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
pub unsafe fn builtin_impl_locale_prototype_maximize(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::maximize(isolate, DirectHandle::from_handle(locale)), JSLocale);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMaximize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_maximize(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
pub unsafe fn builtin_impl_locale_prototype_minimize(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::minimize(isolate, DirectHandle::from_handle(locale)), JSLocale);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMinimize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_calendars(isolate, DirectHandle::from_handle(locale)), JSArray);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCalendars(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_collations(isolate, DirectHandle::from_handle(locale)), JSArray);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCollations(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_hour_cycles(isolate, DirectHandle::from_handle(locale)), JSArray);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetHourCycles(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(
        isolate,
        JSLocale::get_numbering_systems(isolate, DirectHandle::from_handle(locale)),
        JSArray
    );
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetNumberingSystems(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_text_info(isolate, DirectHandle::from_handle(locale)), JSObject);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTextInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_time_zones(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTimeZones(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_week_info(isolate, DirectHandle::from_handle(locale)), JSObject);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetWeekInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.RelativeTimeFormat.supportedLocalesOf".as_ptr(),
            JSRelativeTimeFormat::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_relative_time_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let format_holder = cast::<JSRelativeTimeFormat, JSAny, _, Handle<JSRelativeTimeFormat>>(args.receiver());
    let value_obj = args.at_or_undefined(isolate, 1);
    let unit_obj = args.at_or_undefined(isolate, 2);
    return_result_or_failure!(
        isolate,
        JSRelativeTimeFormat::format(isolate, value_obj, unit_obj, DirectHandle::from_handle(format_holder)),
        String
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_relative_time_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let format_holder = cast::<JSRelativeTimeFormat, JSAny, _, Handle<JSRelativeTimeFormat>>(args.receiver());
    let value_obj = args.at_or_undefined(isolate, 1);
    let unit_obj = args.at_or_undefined(isolate, 2);
    return_result_or_failure!(
        isolate,
        JSRelativeTimeFormat::format_to_parts(isolate, value_obj, unit_obj, DirectHandle::from_handle(format_holder)),
        JSArray
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_format_to_parts(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
pub unsafe fn builtin_impl_locale_prototype_language(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // CHECK_RECEIVER will case locale_holder to JSLocale.
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::language(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeLanguage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_language(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
pub unsafe fn builtin_impl_locale_prototype_script(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::script(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeScript(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_script(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
pub unsafe fn builtin_impl_locale_prototype_region(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::region(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeRegion(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_region(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
pub unsafe fn builtin_impl_locale_prototype_variants(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::variants(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeVariants(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_variants(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
pub unsafe fn builtin_impl_locale_prototype_base_name(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    TaggedObject::from_tagged_impl(JSLocale::base_name(isolate, DirectHandle::from_handle(locale)).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeBaseName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_base_name(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
pub unsafe fn builtin_impl_locale_prototype_calendar(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::calendar(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCalendar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_calendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
pub unsafe fn builtin_impl_locale_prototype_case_first(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::case_first(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCaseFirst(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_case_first(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
pub unsafe fn builtin_impl_locale_prototype_collation(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::collation(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCollation(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::first_day_of_week(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeFirstDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_first_day_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
pub unsafe fn builtin_impl_locale_prototype_hour_cycle(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::hour_cycle(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeHourCycle(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_hour_cycle(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
pub unsafe fn builtin_impl_locale_prototype_numeric(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::numeric(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    JSLocale::numbering_system(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumberingSystem(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_numbering_system(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
pub unsafe fn builtin_impl_locale_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let locale = cast::<JSLocale, JSAny, _, Handle<JSLocale>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSLocale::to_string_isolate(isolate, DirectHandle::from_handle(locale)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_relative_time_format(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let format_holder = cast::<JSRelativeTimeFormat, JSAny, _, Handle<JSRelativeTimeFormat>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSRelativeTimeFormat::resolved_options(isolate, DirectHandle::from_handle(format_holder)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.resolvedOptions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn is_fast_locale(maybe_locale: TaggedObject) -> bool {
    let no_gc = DisallowGarbageCollection::new();
    if !is_seq_one_byte_string(maybe_locale) {
        return false;
    }
    let locale = cast::<SeqOneByteString, Object, _, Tagged<SeqOneByteString>>(maybe_locale);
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
    !Intl::locale_requires_special_case_mapping(string_view::with_value(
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
    let maybe_locale = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    if is_null_or_undefined(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.toLocaleUpperCase".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let mut string = DirectHandle::<String>::new();
    if !Object::to_string_js_any::<_, MaybeHandle<String>, _, Handle<Object>>(isolate, args.receiver())
        .to_direct_handle(&raw mut string)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let can_use_fast_path: bool = if is_undefined_object(maybe_locale.deref_object()) {
        !Isolate::default_locale_may_require_special_case_mapping(isolate)
    } else {
        is_fast_locale(maybe_locale.deref_object())
    };
    if can_use_fast_path {
        string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
        return_result_or_failure!(isolate, Intl::convert_to_upper(isolate, string), String);
    } else {
        return_result_or_failure!(
            isolate,
            Intl::string_locale_convert_case(isolate, string, true, maybe_locale),
            String
        );
    }
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToLocaleUpperCase(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_plural_rules(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let plural_rules_holder = cast::<JSPluralRules, JSAny, _, Handle<JSPluralRules>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSPluralRules::resolved_options(isolate, DirectHandle::from_handle(plural_rules_holder)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_plural_rules(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let plural_rules = cast::<JSPluralRules, JSAny, _, Handle<JSPluralRules>>(args.receiver());
    // 3. Let n be ? ToNumber(value).
    let mut number = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut number,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, number)
    );
    let number_double = Object::number_value_object(number.deref_object());
    // 4. Return ! ResolvePlural(pr, n).
    return_result_or_failure!(
        isolate,
        JSPluralRules::resolve_plural(isolate, DirectHandle::from_handle(plural_rules), number_double),
        String
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelect(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_plural_rules(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let plural_rules = cast::<JSPluralRules, JSAny, _, Handle<JSPluralRules>>(args.receiver());
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    let start = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let end = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_internalized_string(
                MessageTemplate::Invalid,
                FactoryBase::start_range_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                start
            )
        );
    }
    if is_undefined_object(end.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_internalized_string(
                MessageTemplate::Invalid,
                FactoryBase::end_range_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                end
            )
        );
    }
    // 4. Let x be ? ToNumber(start).
    let mut x = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut x,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, start)
    );
    // 5. Let y be ? ToNumber(end).
    let mut y = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut y,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, end)
    );
    // 6. Return ! ResolvePluralRange(pr, x, y).
    if is_nan(x.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_2_args_object_direct_handle(
                MessageTemplate::Invalid,
                FactoryBase::start_range_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                x
            )
        );
    }
    if is_nan(y.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_2_args_object_direct_handle(
                MessageTemplate::Invalid,
                FactoryBase::end_range_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                y
            )
        );
    }
    return_result_or_failure!(
        isolate,
        JSPluralRules::resolve_plural_range(
            isolate,
            DirectHandle::from_handle(plural_rules),
            Object::number_value_object(x.deref_object()),
            Object::number_value_object(y.deref_object())
        ),
        String
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelectRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.PluralRules.supportedLocalesOf".as_ptr(),
            JSPluralRules::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_supported_locales_of(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.collator
    pub unsafe fn CollatorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::Collator);
    call_or_construct_constructor::<JSCollator, Handle<JSCollator>, _>(args, isolate, c"Intl.Collator".as_ptr())
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
    pub unsafe fn CollatorPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_prototype_resolved_options(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_collator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let collator_holder = cast::<JSCollator, JSAny, _, Handle<JSCollator>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSCollator::resolved_options(isolate, DirectHandle::from_handle(collator_holder)).deref().base.base,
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_supported_locales_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_supported_locales_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.Collator.supportedLocalesOf".as_ptr(),
            JSCollator::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
    pub unsafe fn CollatorPrototypeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_collator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let collator = cast::<JSCollator, JSAny, _, Handle<JSCollator>>(args.receiver());
    // 4. If collator.[[BoundCompare]] is undefined, then
    let bound_compare = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSCollator::bound_compare(collator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_compare.deref_object()) {
        rt::dcheck!(is_js_function(bound_compare.deref_object()));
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
        TaggedUnion::from_tagged(new_bound_compare_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 5. Return collator.[[BoundCompare]].
    TaggedObject::from_tagged_impl(new_bound_compare_function.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-collator-compare-functions
    pub unsafe fn CollatorInternalCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-collator-compare-functions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_internal_compare(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_collator_internal_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    // 1. Let collator be F.[[Collator]].
    // 2. Assert: Type(collator) is Object and collator has an
    // [[InitializedCollator]] internal slot.
    let collator = DirectHandle::with_object(
        cast::<JSCollator, Object, _, Tagged<JSCollator>>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    // 3. If x is not provided, let x be undefined.
    let x = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    // 4. If y is not provided, let y be undefined.
    let y = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    // 5. Let X be ? ToString(x).
    let mut string_x = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut string_x,
        Object::to_string::<_, MaybeDirectHandle<String>, DirectHandle<String>>(isolate, x)
    );
    // 6. Let Y be ? ToString(y).
    let mut string_y = DirectHandle::<String>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut string_y,
        Object::to_string::<_, MaybeDirectHandle<String>, DirectHandle<String>>(isolate, y)
    );
    // 7. Return CompareStrings(collator, X, Y).
    rt::scoped!(
        ManagedPtr<Collator>,
        icu_collator =
            Managed::ptr::<{ ICU_COLLATOR_TAG }>(JSCollator::icu_collator(collator.arrow().arrow().arrow()).arrow())
    );
    rt::check!(
        !ManagedPtr::<Collator>::eq(&raw const icu_collator, ptr::null_mut()),
        v8_fatal,
        c"(icu_collator) != nullptr"
    );
    let result = Intl::compare_strings(
        isolate,
        ManagedPtr::deref(&raw mut icu_collator),
        string_x,
        string_y,
        CompareStringsOptions::None,
    );
    // See StringPrototypeLocaleCompareIntl: the inline fast path relies on
    // ICU's UCollationResult enum range {-1, 0, 1}.
    rt::dcheck!(result == -1 || result == 0 || result == 1);
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

/// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
pub unsafe fn builtin_impl_segment_iterator_prototype_next(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let method_name: *const i8 = c"%SegmentIterator.prototype%.next".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segment_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let segment_iterator = cast::<JSSegmentIterator, JSAny, _, Handle<JSSegmentIterator>>(args.receiver());
    return_result_or_failure!(
        isolate,
        JSSegmentIterator::next(isolate, DirectHandle::from_handle(segment_iterator)),
        JSReceiver
    );
}

impl CppBuiltin {
    pub unsafe fn SegmentIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    let locales = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.Segmenter.supportedLocalesOf".as_ptr(),
            JSSegmenter::get_available_locales(),
            locales,
            options
        ),
        JSObject
    );
}

impl CppBuiltin {
    pub unsafe fn SegmenterSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_segmenter(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let segmenter = cast::<JSSegmenter, JSAny, _, Handle<JSSegmenter>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSSegmenter::resolved_options(isolate, DirectHandle::from_handle(segmenter)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_prototype_resolved_options(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
pub unsafe fn builtin_impl_segmenter_prototype_segment(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segmenter(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let segmenter = cast::<JSSegmenter, JSAny, _, Handle<JSSegmenter>>(args.receiver());
    let input_text = args.at_or_undefined(isolate, 1);
    // 3. Let string be ? ToString(string).
    let mut string = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut string,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, input_text)
    );
    // 4. Return ? CreateSegmentsObject(segmenter, string).
    return_result_or_failure!(
        isolate,
        JSSegments::create(isolate, DirectHandle::from_handle(segmenter), string),
        JSSegments
    );
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_js_segments(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let segments = cast::<JSSegments, JSAny, _, Handle<JSSegments>>(args.receiver());
    let index = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    // 6. Let n be ? ToInteger(index).
    let mut n = 0.0f64;
    assign_return_failure_on_exception_4!(isolate, &raw mut n, Object::integer_value_direct_handle(isolate, index));
    return_result_or_failure!(isolate, JSSegments::containing(isolate, DirectHandle::from_handle(segments), n));
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeContaining(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segments_prototype_containing(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
pub unsafe fn builtin_impl_segments_prototype_iterator(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let method_name: *const i8 = c"%SegmentIsPrototype%[@@iterator]".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segments(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let segments = cast::<JSSegments, JSAny, _, Handle<JSSegments>>(args.receiver());
    rt::scoped!(
        CppGCManagedPtr<IcuBreakIteratorWithText>,
        iterator_with_text = CppGCManaged::ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>(
            JSSegments::icu_iterator_with_text(segments.arrow().arrow()).arrow()
        )
    );
    return_result_or_failure!(
        isolate,
        JSSegmentIterator::create(
            isolate,
            direct_handle_tagged::<String, Tagged<String>>(JSSegments::raw_string(segments.arrow().arrow()), isolate),
            IcuBreakIteratorWithText::iterator(CppGCManagedPtr::arrow_mut(&raw mut iterator_with_text)),
            JSSegments::granularity(segments.arrow().arrow())
        ),
        JSSegmentIterator
    );
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeIterator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segments_prototype_iterator(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    call_or_construct_constructor::<JSV8BreakIterator, _, _>(args, isolate, c"Intl.v8BreakIterator".as_ptr())
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle<JSV8BreakIterator>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSV8BreakIterator::resolved_options(isolate, DirectHandle::from_handle(break_iterator)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_jsv8_break_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle<JSV8BreakIterator>>(args.receiver());
    let bound_adopt_text = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_adopt_text(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_adopt_text.deref_object()) {
        rt::dcheck!(is_js_function(bound_adopt_text.deref_object()));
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
        TaggedUnion::from_tagged(new_bound_adopt_text_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_adopt_text(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_adopt_text(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            bound_function_context_slot::BOUND_FUNCTION,
        )),
        isolate,
    );
    let input_text = args.at_or_undefined(isolate, 1);
    let mut text = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut text,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, input_text)
    );
    JSV8BreakIterator::adopt_text(isolate, break_iterator, text);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalAdoptText(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_jsv8_break_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle<JSV8BreakIterator>>(args.receiver());
    let bound_first = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_first(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_first.deref_object()) {
        rt::dcheck!(is_js_function(bound_first.deref_object()));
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
        TaggedUnion::from_tagged(new_bound_first_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_first(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_first(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(Context::get_no_cell(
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_jsv8_break_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle<JSV8BreakIterator>>(args.receiver());
    let bound_next = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_next(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_next.deref_object()) {
        rt::dcheck!(is_js_function(bound_next.deref_object()));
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
        TaggedUnion::from_tagged(new_bound_next_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_next(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_next(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(Context::get_no_cell(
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_jsv8_break_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle<JSV8BreakIterator>>(args.receiver());
    let bound_current = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_current(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_current.deref_object()) {
        rt::dcheck!(is_js_function(bound_current.deref_object()));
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
        TaggedUnion::from_tagged(new_bound_current_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_current(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_current(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(Context::get_no_cell(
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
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
    if !is_jsv8_break_iterator(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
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
            ptr::null_mut(),
            false,
        );
    }
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle<JSV8BreakIterator>>(args.receiver());
    let bound_break_type = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(JSV8BreakIterator::bound_break_type(break_iterator.arrow().arrow()).base.base),
        isolate,
    );
    if !is_undefined_object(bound_break_type.deref_object()) {
        rt::dcheck!(is_js_function(bound_break_type.deref_object()));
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
        TaggedUnion::from_tagged(new_bound_break_type_function.deref()),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_break_type(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_break_type(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::with_object(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(Context::get_no_cell(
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_break_type(args, isolate).base.ptr()
    }
}
