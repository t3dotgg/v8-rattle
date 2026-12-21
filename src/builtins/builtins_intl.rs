// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::just;
use crate::lib::ctype::isalpha;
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
    return_result_or_failure_2, return_result_or_failure_3, return_result_or_failure_4, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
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
use crate::src::objects::managed::{CppGCManagedPtr, ManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined, is_undefined_object};
use crate::src::objects::option_utils::coerce_options_to_object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_js_function};

/// https://tc39.es/ecma262/#sec-string.prototype.touppercase
pub unsafe fn builtin_impl_string_prototype_to_upper_case_intl(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if is_null_or_undefined(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::CalledOnNullOrUndefined,
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"String.prototype.toUpperCase".p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut string = <DirectHandle<String>>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle_direct_handle_ptr(string.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    return_result_or_failure_2!(isolate, Intl::convert_to_upper(isolate, string));
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToUpperCaseIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-string.prototype.touppercase
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_to_upper_case_intl(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.prototype.normalize
pub unsafe fn builtin_impl_string_prototype_normalize_intl(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::StringNormalize);
    if is_null_or_undefined(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::CalledOnNullOrUndefined,
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"String.prototype.normalize".p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut string = <DirectHandle<String>>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle_direct_handle_ptr(string.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let form_input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_2!(isolate, Intl::normalize(isolate, string, form_input));
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeNormalizeIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma262/#sec-string.prototype.normalize
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_normalize_intl(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sup-properties-of-the-string-prototype-object
/// https://tc39.es/ecma402/section 19.1.1.
///   String.prototype.localeCompare ( that [ , locales [ , options ] ] )
/// This implementation supersedes the definition provided in ES6.
pub unsafe fn builtin_impl_string_prototype_locale_compare_intl(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::StringLocaleCompare);
    if is_null_or_undefined(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::CalledOnNullOrUndefined,
                        isolate.factory().new_string_from_ascii_checked(
                            *BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD.p(),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut str1 = <DirectHandle<String>>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle_direct_handle_ptr(str1.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let mut str2 = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        str2.p(),
        Object::to_string_object_handle(isolate, args.at_or_undefined(isolate, 1))
    );
    let result = Intl::string_locale_compare(
        isolate,
        str1,
        str2,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        *BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD.p(),
    );
    if !result.has_value() {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // The localeCompare inline fast path (StringLocaleCompareIntlOp) types
    // the result as kMinusOneOrZeroOrOne; keep this in sync with ICU's
    // UCollationResult enum.
    // DCHECK(result.value() == -1 || result.value() == 0 || result.value() == 1);
    TaggedObject::from_tagged_impl(Smi::from_int(*result.value_mut()).base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeLocaleCompareIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sup-properties-of-the-string-prototype-object
        // https://tc39.es/ecma402/section 19.1.1.
        //   String.prototype.localeCompare ( that [ , locales [ , options ] ] )
        // This implementation supersedes the definition provided in ES6.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_locale_compare_intl(args, isolate).ptr()
    }
}

pub static BUILTIN_IMPL_STRING_PROTOTYPE_LOCALE_COMPARE_INTL_METHOD: rt::Const<Ptr<i8>> =
    rt::Const::new(Ptr::new(c"String.prototype.localeCompare".as_ptr()));

pub unsafe fn builtin_impl_v8_break_iterator_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.v8BreakIterator.supportedLocalesOf".p(),
            JSV8BreakIterator::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_supported_locales_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
pub unsafe fn builtin_impl_number_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.NumberFormat.supportedLocalesOf".p(),
            JSNumberFormat::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    pub unsafe fn NumberFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_supported_locales_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
pub unsafe fn builtin_impl_number_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.NumberFormat.prototype.formatToParts".p();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_number_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let number_format = cast::<JSNumberFormat, JSAny, _, Handle_2<JSNumberFormat>>(args.receiver());
    let x: Handle<Object> = if args.length() >= 2 {
        args.at::<Handle<Object>>(1)
    } else {
        Handle::<Object>::from_handle(isolate.factory().nan_value())
    };
    return_result_or_failure_4!(
        isolate,
        JSNumberFormat::format_to_parts(isolate, DirectHandle::from_handle(number_format), x)
    );
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_to_parts(args, isolate).ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn DateTimeFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_resolved_options(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.DateTimeFormat.prototype.resolvedOptions".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_receiver(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let format_holder = cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(args.receiver());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut date_time_format = <DirectHandle<JSDateTimeFormat>>::new();
    assign_return_failure_on_exception!(
        isolate,
        date_time_format.p(),
        JSDateTimeFormat::unwrap_date_time_format(isolate, format_holder)
    );
    return_result_or_failure_3!(isolate, JSDateTimeFormat::resolved_options(isolate, date_time_format));
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
    pub unsafe fn DateTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_supported_locales_of(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.DateTimeFormat.supportedLocalesOf".p(),
            JSDateTimeFormat::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formattoparts
    pub unsafe fn DateTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formattoparts
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format_to_parts(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.DateTimeFormat.prototype.formatToParts".p();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let date_format_holder = cast::<JSObject, JSAny, _, Handle_2<JSObject>>(args.receiver());
    let factory = isolate.factory();
    if !is_js_date_time_format_heap_object(date_format_holder.deref().base) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_js_object_handle(
                MessageTemplate::IncompatibleMethodReceiver,
                factory.new_string_from_ascii_checked(method_name, AllocationType::Young),
                date_format_holder
            )
        );
    }
    let dtf = cast::<JSDateTimeFormat, JSObject, _, Handle_2<JSDateTimeFormat>>(date_format_holder);
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_4!(
        isolate,
        JSDateTimeFormat::format_to_parts(isolate, DirectHandle::from_handle(dtf), x, false, method_name)
    );
}

/// Common code for DateTimeFormatPrototypeFormatRange(|ToParts)
pub unsafe fn date_time_format_range_js_array(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !is_js_date_time_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let dtf = cast::<JSDateTimeFormat, JSAny, _, Handle_2<JSDateTimeFormat>>(args.receiver());
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let end_date = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start_date.deref_object()) || is_undefined_object(end_date.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidTimeValue));
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    // DCHECK(__isolate__->has_exception());
    // DCHECK(!__isolate__->has_exception());
    return_result_or_failure_4!(
        isolate,
        JSDateTimeFormat::format_range_to_parts(
            isolate,
            DirectHandle::from_handle(dtf),
            start_date,
            end_date,
            method_name
        )
    );
}

pub unsafe fn date_time_format_range_string(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !is_js_date_time_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let dtf = cast::<JSDateTimeFormat, JSAny, _, Handle_2<JSDateTimeFormat>>(args.receiver());
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let end_date = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start_date.deref_object()) || is_undefined_object(end_date.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::InvalidTimeValue));
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    // DCHECK(__isolate__->has_exception());
    // DCHECK(!__isolate__->has_exception());
    return_result_or_failure_2!(
        isolate,
        JSDateTimeFormat::format_range(isolate, DirectHandle::from_handle(dtf), start_date, end_date, method_name)
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrange
    pub unsafe fn DateTimeFormatPrototypeFormatRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrange
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format_range(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format_range(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.DateTimeFormat.prototype.formatRange".p();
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatrangetoparts
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format_range_to_parts(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format_range_to_parts(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.DateTimeFormat.prototype.formatRangeToParts".p();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    date_time_format_range_js_array(args, isolate, method_name)
}

pub unsafe fn create_bound_function(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    builtin: Builtin,
    len: i32,
) -> DirectHandle<JSFunction> {
    let native_context = <DirectHandle<NativeContext>>::with_object(isolate.context().native_context(), isolate);
    let context = isolate.factory().new_builtin_context(native_context, bound_function_context_slot::LENGTH);
    context.set_no_cell(
        bound_function_context_slot::BOUND_FUNCTION,
        TaggedObject::from_tagged_impl(object.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let info = <DirectHandle<SharedFunctionInfo>>::from_handle(isolate.factory().new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().empty_string()),
        builtin,
        len,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    rt::local!(t = JSFunctionBuilder::construct(isolate, info, context));
    DirectHandle::from_handle(t.set_map(DirectHandle::from_handle(isolate.function_without_prototype_map())).build())
}

/// Common code shared between DateTimeFormatConstructor and
/// NumberFormatConstructor
pub unsafe fn legacy_format_constructor_js_date_time_format(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    feature: UseCounterFeature,
    constructor: DirectHandle<JSAny, Handle<JSAny>>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    isolate.count_usage(feature);
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be new_target.
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        <DirectHandle<JSReceiver>>::from_handle_js_function(args.target())
    } else {
        <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = <DirectHandle<Map>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = <DirectHandle<JSDateTimeFormat>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception!(
        isolate,
        format.p(),
        JSDateTimeFormat::make(isolate, map, locales, options, method_name)
    );
    // 4. Let this be the this value.
    if is_undefined(args.new_target().deref_heap_object()) {
        let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.receiver());
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_failure_on_exception_4!(
            isolate,
            ordinary_has_instance_obj.p(),
            Object::ordinary_has_instance(isolate, constructor, receiver)
        );
        if Object::boolean_value(ordinary_has_instance_obj.deref_object(), isolate) {
            if !is_js_receiver(receiver.deref().base) {
                throw_new_error_return_failure!(
                    isolate,
                    new_type_error_with_2_args_js_any_direct_handle_string(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        receiver
                    )
                );
            }
            let rec = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(receiver);
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            desc.set_value(DirectHandle::from_direct_handle_js_date_time_format(format));
            desc.set_writable(false);
            desc.set_enumerable(false);
            desc.set_configurable(false);
            let success = JSReceiver::define_own_property(
                isolate,
                rec,
                DirectHandle::from_handle_symbol(isolate.factory().intl_fallback_symbol()),
                desc.p(),
                just(ShouldThrow::ThrowOnError),
            );
            maybe_return!(
                success,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
            );
            check!(success.from_just(), c"success.FromJust()");
            // b. b. Return this.
            return receiver.deref().base;
        }
    }
    // 6. Return format.
    TaggedObject::from_tagged_impl(format.deref().base.base)
}

pub unsafe fn legacy_format_constructor_js_number_format(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    feature: UseCounterFeature,
    constructor: DirectHandle<JSAny, Handle<JSAny>>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    isolate.count_usage(feature);
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be new_target.
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        <DirectHandle<JSReceiver>>::from_handle_js_function(args.target())
    } else {
        <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = <DirectHandle<Map>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = <DirectHandle<JSNumberFormat>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception!(
        isolate,
        format.p(),
        JSNumberFormat::make(isolate, map, locales, options, method_name)
    );
    // 4. Let this be the this value.
    if is_undefined(args.new_target().deref_heap_object()) {
        let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.receiver());
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_failure_on_exception_4!(
            isolate,
            ordinary_has_instance_obj.p(),
            Object::ordinary_has_instance(isolate, constructor, receiver)
        );
        if Object::boolean_value(ordinary_has_instance_obj.deref_object(), isolate) {
            if !is_js_receiver(receiver.deref().base) {
                throw_new_error_return_failure!(
                    isolate,
                    new_type_error_with_2_args_js_any_direct_handle_string(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                        receiver
                    )
                );
            }
            let rec = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(receiver);
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            desc.set_value(DirectHandle::from_direct_handle_js_number_format(format));
            desc.set_writable(false);
            desc.set_enumerable(false);
            desc.set_configurable(false);
            let success = JSReceiver::define_own_property(
                isolate,
                rec,
                DirectHandle::from_handle_symbol(isolate.factory().intl_fallback_symbol()),
                desc.p(),
                just(ShouldThrow::ThrowOnError),
            );
            maybe_return!(
                success,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
            );
            check!(success.from_just(), c"success.FromJust()");
            // b. b. Return this.
            return receiver.deref().base;
        }
    }
    // 6. Return format.
    TaggedObject::from_tagged_impl(format.deref().base.base)
}

/// Common code shared by ListFormat, RelativeTimeFormat, PluralRules, and
/// Segmenter
pub unsafe fn disallow_call_constructor<T: Copy>(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    feature: UseCounterFeature,
    method_name: Ptr<i8>,
) -> TaggedObject
where
    T: Make,
{
    isolate.count_usage(feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::ConstructorNotFunction,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let new_target = <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
        args.new_target(),
    ));
    let mut map = <DirectHandle<Map>>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = <DirectHandle<T>>::new();
    if !<T as Make>::make(isolate, map, locales, options, method_name).to(result.p()) {
        // DCHECK(__isolate__->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // DCHECK(!__isolate__->has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub trait Make: Sized {
    unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self>;
}

/// Common code shared by Collator and V8BreakIterator
pub unsafe fn call_or_construct_constructor_js_collator(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        <DirectHandle<JSReceiver>>::from_handle_js_function(args.target())
    } else {
        <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = <DirectHandle<Map>>::new();
    // DCHECK((isolate)->has_exception());
    // DCHECK(__isolate__->has_exception());
    // DCHECK(!__isolate__->has_exception());
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    return_result_or_failure!(isolate, JSCollator::make(isolate, map, locales, options, method_name), JSCollator);
}

pub unsafe fn call_or_construct_constructor_jsv8_break_iterator(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    let new_target: DirectHandle<JSReceiver> = if is_undefined(args.new_target().deref_heap_object()) {
        <DirectHandle<JSReceiver>>::from_handle_js_function(args.target())
    } else {
        <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
            args.new_target(),
        ))
    };
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = <DirectHandle<Map>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    let mut result = <DirectHandle<JSV8BreakIterator>>::new();
    if !JSV8BreakIterator::make(isolate, map, locales, options, method_name).to(result.p()) {
        // DCHECK(__isolate__->has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // DCHECK(!__isolate__->has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    // Intl.DisplayNames

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn DisplayNamesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // Intl.DisplayNames

        // https://tc39.es/ecma402/#sec-Intl.DisplayNames
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_display_names_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSDisplayNames>(
        args,
        isolate,
        UseCounterFeature::DisplayNames,
        c"Intl.DisplayNames".p(),
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
    pub unsafe fn DisplayNamesPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_prototype_resolved_options(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_display_names_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_display_names(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.DisplayNames.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let holder = cast::<JSDisplayNames, JSAny, _, Handle_2<JSDisplayNames>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.supportedLocalesOf
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_supported_locales_of(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_display_names_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.DisplayNames.supportedLocalesOf".p(),
            JSDisplayNames::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn DisplayNamesPrototypeOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_display_names_prototype_of(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_display_names_prototype_of(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_display_names(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.DisplayNames.prototype.of".p(),
                            AllocationType::Young,
                        ),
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
    let holder = cast::<JSDisplayNames, JSAny, _, Handle_2<JSDisplayNames>>(args.receiver());
    let code_obj = args.at_or_undefined(isolate, 1);
    return_result_or_failure!(isolate, JSDisplayNames::of(isolate, DirectHandle::from_handle(holder), code_obj));
}

impl CppBuiltin {
    //
    // Intl.DurationFormat

    /// https://tc39.es/ecma402/#sec-intl-durationformat-constructor
    pub unsafe fn DurationFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        //
        // Intl.DurationFormat
        //

        // https://tc39.es/ecma402/#sec-intl-durationformat-constructor
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSDurationFormat>(
        args,
        isolate,
        UseCounterFeature::DurationFormat,
        c"Intl.DurationFormat".p(),
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.resolvedOptions
    pub unsafe fn DurationFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.resolvedOptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_resolved_options(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.DurationFormat.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let holder = cast::<JSDurationFormat, JSAny, _, Handle_2<JSDurationFormat>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.supportedLocalesOf
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_supported_locales_of(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.DurationFormat.supportedLocalesOf".p(),
            JSDurationFormat::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.format
    pub unsafe fn DurationFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.format
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_format(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_format(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.DurationFormat.prototype.format".p(),
                            AllocationType::Young,
                        ),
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
    let holder = cast::<JSDurationFormat, JSAny, _, Handle_2<JSDurationFormat>>(args.receiver());
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure_2!(
        isolate,
        JSDurationFormat::format(isolate, DirectHandle::from_handle(holder), DirectHandle::from_handle(value))
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
    pub unsafe fn DurationFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_duration_format_prototype_format_to_parts(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_duration_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_duration_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.DurationFormat.prototype.formatToParts".p(),
                            AllocationType::Young,
                        ),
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
    let holder = cast::<JSDurationFormat, JSAny, _, Handle_2<JSDurationFormat>>(args.receiver());
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure_4!(
        isolate,
        JSDurationFormat::format_to_parts(isolate, DirectHandle::from_handle(holder), DirectHandle::from_handle(value))
    );
}

//
// Intl.NumberFormat

//
// Intl.NumberFormat

/// https://tc39.es/ecma402/#sec-intl.numberformat
pub unsafe fn builtin_impl_number_format_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    legacy_format_constructor_js_number_format(
        args,
        isolate,
        UseCounterFeature::NumberFormat,
        DirectHandle::from_handle_js_function(isolate.intl_number_format_function()),
        c"Intl.NumberFormat".p(),
    )
}

impl CppBuiltin {
    pub unsafe fn NumberFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        //
        // Intl.NumberFormat
        //

        // https://tc39.es/ecma402/#sec-intl.numberformat
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
pub unsafe fn builtin_impl_number_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name = c"Intl.NumberFormat.prototype.resolvedOptions".p();
    // 1. Let nf be the this value.
    // 2. If Type(nf) is not Object, throw a TypeError exception.
    if !is_js_receiver(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let number_format_holder = cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(args.receiver());
    // 3. Let nf be ? UnwrapNumberFormat(nf)
    let mut number_format = <DirectHandle<JSNumberFormat>>::new();
    assign_return_failure_on_exception!(
        isolate,
        number_format.p(),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_resolved_options(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
pub unsafe fn builtin_impl_number_format_prototype_format_number(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.NumberFormat.prototype.format".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let nf be the this value.
    // 2. If Type(nf) is not Object, throw a TypeError exception.
    if !is_js_receiver(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let receiver = cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(args.receiver());
    // 3. Let nf be ? UnwrapNumberFormat(nf).
    let mut number_format = <DirectHandle<JSNumberFormat>>::new();
    assign_return_failure_on_exception!(
        isolate,
        number_format.p(),
        JSNumberFormat::unwrap_number_format(isolate, DirectHandle::from_handle(receiver))
    );
    let bound_format = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(number_format.bound_format().base.base),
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
    number_format.set_bound_format(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_number(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-number-format-functions
pub unsafe fn builtin_impl_number_format_internal_format_number(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    // 1. Let nf be F.[[NumberFormat]].
    // 2. Assert: Type(nf) is Object and nf has an
    //    [[InitializedNumberFormat]] internal slot.
    let number_format = <DirectHandle<JSNumberFormat>>::with_object(
        cast::<JSNumberFormat, Object, _, Tagged<JSNumberFormat>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
        isolate,
    );
    // 3. If value is not provided, let value be undefined.
    let value = args.at_or_undefined(isolate, 1);
    return_result_or_failure_2!(isolate, JSNumberFormat::number_format_function(isolate, number_format, value));
}

impl CppBuiltin {
    pub unsafe fn NumberFormatInternalFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-number-format-functions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_internal_format_number(args, isolate).ptr()
    }
}

/// Common code for NumberFormatPrototypeFormatRange(|ToParts)
pub unsafe fn number_format_range_js_array(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !is_js_number_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let nf = cast::<JSNumberFormat, JSAny, _, Handle_2<JSNumberFormat>>(args.receiver());
    let start = args.at_or_undefined(isolate, 1);
    let end = args.at_or_undefined(isolate, 2);
    let factory = isolate.factory();
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if is_undefined_object(start.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"start\0")), AllocationType::Young),
                start
            )
        );
    }
    if is_undefined_object(end.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"end\0")), AllocationType::Young),
                end
            )
        );
    }
    // DCHECK(__isolate__->has_exception());
    // DCHECK(!__isolate__->has_exception());
    return_result_or_failure_4!(
        isolate,
        JSNumberFormat::format_numeric_range_to_parts(isolate, DirectHandle::from_handle(nf), start, end)
    );
}

pub unsafe fn number_format_range_string(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
) -> TaggedObject {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !is_js_number_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let nf = cast::<JSNumberFormat, JSAny, _, Handle_2<JSNumberFormat>>(args.receiver());
    let start = args.at_or_undefined(isolate, 1);
    let end = args.at_or_undefined(isolate, 2);
    let factory = isolate.factory();
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if is_undefined_object(start.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"start\0")), AllocationType::Young),
                start
            )
        );
    }
    if is_undefined_object(end.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_handle_string(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"end\0")), AllocationType::Young),
                end
            )
        );
    }
    // DCHECK(__isolate__->has_exception());
    // DCHECK(!__isolate__->has_exception());
    return_result_or_failure_2!(
        isolate,
        JSNumberFormat::format_numeric_range(isolate, DirectHandle::from_handle(nf), start, end)
    );
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
pub unsafe fn builtin_impl_number_format_prototype_format_range(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.NumberFormat.prototype.formatRange".p();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    number_format_range_string(args, isolate, method_name)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_range(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
pub unsafe fn builtin_impl_number_format_prototype_format_range_to_parts(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"Intl.NumberFormat.prototype.formatRangeToParts".p();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    number_format_range_js_array(args, isolate, method_name)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatRangeToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_format_prototype_format_range_to_parts(args, isolate).ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat
    pub unsafe fn DateTimeFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    legacy_format_constructor_js_date_time_format(
        args,
        isolate,
        UseCounterFeature::DateTimeFormat,
        DirectHandle::from_handle_js_function(isolate.intl_date_time_format_function()),
        c"Intl.DateTimeFormat".p(),
    )
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
    pub unsafe fn DateTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_prototype_format(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_prototype_format(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.DateTimeFormat.prototype.format".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let dtf be this value.
    // 2. If Type(dtf) is not Object, throw a TypeError exception.
    if !is_js_receiver(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let receiver = cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(args.receiver());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut format = <DirectHandle<JSDateTimeFormat>>::new();
    assign_return_failure_on_exception!(
        isolate,
        format.p(),
        JSDateTimeFormat::unwrap_date_time_format(isolate, receiver)
    );
    let bound_format = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(format.bound_format().base.base),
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
    format.set_bound_format(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-datetime-format-functions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_time_format_internal_format(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_date_time_format_internal_format(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    // 1. Let dtf be F.[[DateTimeFormat]].
    // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
    // internal slot.
    let date_format_holder = <DirectHandle<JSDateTimeFormat>>::with_object(
        cast::<JSDateTimeFormat, Object, _, Tagged<JSDateTimeFormat>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
        isolate,
    );
    let date = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_2!(
        isolate,
        JSDateTimeFormat::date_time_format(isolate, date_format_holder, date, c"DateTime Format Functions".p())
    );
}

/// https://tc39.es/ecma402/#sec-intl.getcanonicallocales
pub unsafe fn builtin_impl_intl_get_canonical_locales(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_4!(isolate, Intl::get_canonical_locales(isolate, locales));
}

impl CppBuiltin {
    pub unsafe fn IntlGetCanonicalLocales(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.getcanonicallocales
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_intl_get_canonical_locales(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.supportedvaluesof
pub unsafe fn builtin_impl_intl_supported_values_of(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    return_result_or_failure_4!(isolate, Intl::supported_values_of(isolate, locales));
}

impl CppBuiltin {
    pub unsafe fn IntlSupportedValuesOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.supportedvaluesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_intl_supported_values_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl-listformat-constructor
pub unsafe fn builtin_impl_list_format_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSListFormat>(args, isolate, UseCounterFeature::ListFormat, c"Intl.ListFormat".p())
}

impl CppBuiltin {
    pub unsafe fn ListFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl-listformat-constructor
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.listformat.prototype.resolvedoptions
pub unsafe fn builtin_impl_list_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_list_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.ListFormat.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let format_holder = cast::<JSListFormat, JSAny, _, Handle_2<JSListFormat>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.listformat.prototype.resolvedoptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_prototype_resolved_options(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
pub unsafe fn builtin_impl_list_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.ListFormat.supportedLocalesOf".p(),
            JSListFormat::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    pub unsafe fn ListFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_list_format_supported_locales_of(args, isolate).ptr()
    }
}

//
// Intl.Locale implementation

//
// Intl.Locale implementation

/// https://tc39.es/ecma402/#sec-intl-locale-constructor
pub unsafe fn builtin_impl_locale_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Locale);
    let method_name = c"Intl.Locale".p();
    if is_undefined(args.new_target().deref_heap_object()) {
        // [[Call]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::ConstructorNotFunction,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young)
            )
        );
    }
    // [[Construct]]
    let target = <DirectHandle<JSFunction>>::from_handle(args.target());
    let new_target = <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(
        args.new_target(),
    ));
    let tag = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let mut map = <DirectHandle<Map>>::new();
    // 6. Let locale be ? OrdinaryCreateFromConstructor(NewTarget,
    // %LocalePrototype%, internalSlotsList).
    assign_return_failure_on_exception_2!(isolate, map.p(), JSFunction::get_derived_map(isolate, target, new_target));
    // 7. If Type(tag) is not String or Object, throw a TypeError exception.
    if !is_string(tag.deref_object()) && !is_js_receiver(tag.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::LocaleNotEmpty));
    }
    let mut locale_string = <DirectHandle<String>>::new();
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
            locale_string.p(),
            Object::to_string_object_direct_handle(isolate, tag)
        );
    }
    // 10. Set options to ? CoerceOptionsToObject(options).
    let mut options_object = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        options_object.p(),
        coerce_options_to_object(isolate, options, method_name)
    );
    let mut result = <DirectHandle<JSLocale>>::new();
    if !JSLocale::make(isolate, map, locale_string, options_object).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn LocaleConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        //
        // Intl.Locale implementation
        //

        // https://tc39.es/ecma402/#sec-intl-locale-constructor
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
pub unsafe fn builtin_impl_locale_prototype_maximize(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.maximize".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    let mut result = <DirectHandle<JSLocale>>::new();
    if !JSLocale::maximize(isolate, DirectHandle::from_handle(locale)).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMaximize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_maximize(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
pub unsafe fn builtin_impl_locale_prototype_minimize(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.minimize".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    let mut result = <DirectHandle<JSLocale>>::new();
    if !JSLocale::minimize(isolate, DirectHandle::from_handle(locale)).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMinimize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_minimize(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
pub unsafe fn builtin_impl_locale_prototype_get_calendars(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getCalendars".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure_4!(isolate, JSLocale::get_calendars(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCalendars(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_calendars(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
pub unsafe fn builtin_impl_locale_prototype_get_collations(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getCollations".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure_4!(isolate, JSLocale::get_collations(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCollations(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_collations(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
pub unsafe fn builtin_impl_locale_prototype_get_hour_cycles(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getHourCycles".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure_4!(isolate, JSLocale::get_hour_cycles(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetHourCycles(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_hour_cycles(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
pub unsafe fn builtin_impl_locale_prototype_get_numbering_systems(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getNumberingSystems".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure_4!(isolate, JSLocale::get_numbering_systems(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetNumberingSystems(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_numbering_systems(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
pub unsafe fn builtin_impl_locale_prototype_get_text_info(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getTextInfo".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure_3!(isolate, JSLocale::get_text_info(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTextInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_text_info(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
pub unsafe fn builtin_impl_locale_prototype_get_time_zones(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getTimeZones".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure!(isolate, JSLocale::get_time_zones(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTimeZones(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_time_zones(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
pub unsafe fn builtin_impl_locale_prototype_get_week_info(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::LocaleInfoFunctions);
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.getWeekInfo".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    return_result_or_failure_3!(isolate, JSLocale::get_week_info(isolate, DirectHandle::from_handle(locale)));
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetWeekInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_get_week_info(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
pub unsafe fn builtin_impl_relative_time_format_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.RelativeTimeFormat.supportedLocalesOf".p(),
            JSRelativeTimeFormat::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_supported_locales_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
pub unsafe fn builtin_impl_relative_time_format_prototype_format(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let relativeTimeFormat be the this value.
    // 2. If Type(relativeTimeFormat) is not Object or relativeTimeFormat does not
    //    have an [[InitializedRelativeTimeFormat]] internal slot whose value is
    //    true, throw a type_error exception.
    if !is_js_relative_time_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.RelativeTimeFormat.prototype.format".p(),
                            AllocationType::Young,
                        ),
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
    let format_holder = cast::<JSRelativeTimeFormat, JSAny, _, Handle_2<JSRelativeTimeFormat>>(args.receiver());
    let value_obj = args.at_or_undefined(isolate, 1);
    let unit_obj = args.at_or_undefined(isolate, 2);
    return_result_or_failure_2!(
        isolate,
        JSRelativeTimeFormat::format(isolate, value_obj, unit_obj, DirectHandle::from_handle(format_holder))
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_format(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
pub unsafe fn builtin_impl_relative_time_format_prototype_format_to_parts(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let relativeTimeFormat be the this value.
    // 2. If Type(relativeTimeFormat) is not Object or relativeTimeFormat does not
    //    have an [[InitializedRelativeTimeFormat]] internal slot whose value is
    //    true, throw a type_error exception.
    if !is_js_relative_time_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.RelativeTimeFormat.prototype.formatToParts".p(),
                            AllocationType::Young,
                        ),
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
    let format_holder = cast::<JSRelativeTimeFormat, JSAny, _, Handle_2<JSRelativeTimeFormat>>(args.receiver());
    let value_obj = args.at_or_undefined(isolate, 1);
    let unit_obj = args.at_or_undefined(isolate, 2);
    return_result_or_failure_4!(
        isolate,
        JSRelativeTimeFormat::format_to_parts(isolate, value_obj, unit_obj, DirectHandle::from_handle(format_holder))
    );
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_format_to_parts(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
pub unsafe fn builtin_impl_locale_prototype_language(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // CHECK_RECEIVER will case locale_holder to JSLocale.
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.language".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::language(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeLanguage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_language(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
pub unsafe fn builtin_impl_locale_prototype_script(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"Intl.Locale.prototype.script".p(), AllocationType::Young),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::script(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeScript(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_script(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
pub unsafe fn builtin_impl_locale_prototype_region(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"Intl.Locale.prototype.region".p(), AllocationType::Young),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::region(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeRegion(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_region(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
pub unsafe fn builtin_impl_locale_prototype_variants(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.variants".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::variants(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeVariants(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_variants(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
pub unsafe fn builtin_impl_locale_prototype_base_name(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.baseName".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    TaggedObject::from_tagged_impl(JSLocale::base_name(isolate, DirectHandle::from_handle(locale)).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeBaseName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_base_name(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
pub unsafe fn builtin_impl_locale_prototype_calendar(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.calendar".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::calendar(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCalendar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_calendar(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
pub unsafe fn builtin_impl_locale_prototype_case_first(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.caseFirst".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::case_first(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCaseFirst(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_case_first(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
pub unsafe fn builtin_impl_locale_prototype_collation(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.collation".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::collation(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCollation(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_collation(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
pub unsafe fn builtin_impl_locale_prototype_first_day_of_week(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.firstDayOfWeek".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::first_day_of_week(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeFirstDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_first_day_of_week(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
pub unsafe fn builtin_impl_locale_prototype_hour_cycle(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.hourCycle".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::hour_cycle(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeHourCycle(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_hour_cycle(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
pub unsafe fn builtin_impl_locale_prototype_numeric(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate
                            .factory()
                            .new_string_from_ascii_checked(c"Intl.Locale.prototype.numeric".p(), AllocationType::Young),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::numeric(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_numeric(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
pub unsafe fn builtin_impl_locale_prototype_numbering_system(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.numberingSystem".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    JSLocale::numbering_system(isolate, DirectHandle::from_handle(locale)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumberingSystem(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_numbering_system(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
pub unsafe fn builtin_impl_locale_prototype_to_string(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_locale(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Locale.prototype.toString".p(),
                            AllocationType::Young,
                        ),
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
    let locale = cast::<JSLocale, JSAny, _, Handle_2<JSLocale>>(args.receiver());
    TaggedObject::from_tagged_impl(
        JSLocale::to_string_isolate(isolate, DirectHandle::from_handle(locale)).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_locale_prototype_to_string(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.constructor
pub unsafe fn builtin_impl_relative_time_format_constructor(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSRelativeTimeFormat>(
        args,
        isolate,
        UseCounterFeature::RelativeTimeFormat,
        c"Intl.RelativeTimeFormat".p(),
    )
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.constructor
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.resolvedOptions
pub unsafe fn builtin_impl_relative_time_format_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_relative_time_format(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.RelativeTimeFormat.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let format_holder = cast::<JSRelativeTimeFormat, JSAny, _, Handle_2<JSRelativeTimeFormat>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.resolvedOptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_relative_time_format_prototype_resolved_options(args, isolate).ptr()
    }
}

pub unsafe fn is_fast_locale(maybe_locale: TaggedObject) -> bool {
    let no_gc = DisallowGarbageCollection::new();
    if !is_seq_one_byte_string(maybe_locale) {
        return false;
    }
    let locale = cast::<SeqOneByteString, Object, _, Tagged<SeqOneByteString>>(maybe_locale);
    let chars = locale.get_chars(no_gc);
    if locale.length() < 2 || isalpha(*chars.add(0) as i32) == 0 || isalpha(*chars.add(1) as i32) == 0 {
        return false;
    }
    if locale.length() != 2
        && (locale.length() != 5
            || *chars.add(2) != b'-'
            || isalpha(*chars.add(3) as i32) == 0
            || isalpha(*chars.add(4) as i32) == 0)
    {
        return false;
    }
    let first = (*chars.add(0) | 0x20) as i8;
    let second = (*chars.add(1) | 0x20) as i8;
    let mut language: [i8; 2] = [first, second];
    !Intl::locale_requires_special_case_mapping(string_view::with_value(language.p().cast(), arraysize!(language)))
}

/// https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
pub unsafe fn builtin_impl_string_prototype_to_locale_upper_case(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_locale = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if is_null_or_undefined(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::CalledOnNullOrUndefined,
                        isolate.factory().new_string_from_ascii_checked(
                            c"String.prototype.toLocaleUpperCase".p(),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }
    let mut string = <DirectHandle<String>>::new();
    if !Object::to_string_js_any_handle(isolate, args.receiver()).to_direct_handle_direct_handle_ptr(string.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let can_use_fast_path: bool = if is_undefined_object(maybe_locale.deref_object()) {
        !isolate.default_locale_may_require_special_case_mapping()
    } else {
        is_fast_locale(maybe_locale.deref_object())
    };
    if can_use_fast_path {
        string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        return_result_or_failure_2!(isolate, Intl::convert_to_upper(isolate, string));
    } else {
        return_result_or_failure_2!(isolate, Intl::string_locale_convert_case(isolate, string, true, maybe_locale));
    }
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToLocaleUpperCase(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_string_prototype_to_locale_upper_case(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules
pub unsafe fn builtin_impl_plural_rules_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSPluralRules>(args, isolate, UseCounterFeature::PluralRules, c"Intl.PluralRules".p())
}

impl CppBuiltin {
    pub unsafe fn PluralRulesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.pluralrules
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
pub unsafe fn builtin_impl_plural_rules_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_plural_rules(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.PluralRules.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let plural_rules_holder = cast::<JSPluralRules, JSAny, _, Handle_2<JSPluralRules>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_prototype_resolved_options(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
pub unsafe fn builtin_impl_plural_rules_prototype_select(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. 1. Let pr be the this value.
    // 2. Perform ? RequireInternalSlot(pr, [[InitializedPluralRules]]).
    if !is_js_plural_rules(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.PluralRules.prototype.select".p(),
                            AllocationType::Young,
                        ),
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
    let plural_rules = cast::<JSPluralRules, JSAny, _, Handle_2<JSPluralRules>>(args.receiver());
    // 3. Let n be ? ToNumber(value).
    let mut number = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(isolate, number.p(), Object::to_number_object_direct_handle(isolate, number));
    let number_double = Object::number_value_object(number.deref_object());
    // 4. Return ! ResolvePlural(pr, n).
    return_result_or_failure_2!(
        isolate,
        JSPluralRules::resolve_plural(isolate, DirectHandle::from_handle(plural_rules), number_double)
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelect(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_prototype_select(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
pub unsafe fn builtin_impl_plural_rules_prototype_select_range(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let pr be the this value.
    // 2. Perform ? RequireInternalSlot(pr, [[InitializedPluralRules]]).
    if !is_js_plural_rules(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.PluralRules.prototype.selectRange".p(),
                            AllocationType::Young,
                        ),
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
    let plural_rules = cast::<JSPluralRules, JSAny, _, Handle_2<JSPluralRules>>(args.receiver());
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    let start = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let end = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    if is_undefined_object(start.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_internalized_string(
                MessageTemplate::Invalid,
                isolate.factory().start_range_string(),
                start
            )
        );
    }
    if is_undefined_object(end.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_internalized_string(
                MessageTemplate::Invalid,
                isolate.factory().end_range_string(),
                end
            )
        );
    }
    // 4. Let x be ? ToNumber(start).
    let mut x = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_3!(isolate, x.p(), Object::to_number_object_direct_handle(isolate, start));
    // 5. Let y be ? ToNumber(end).
    let mut y = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_3!(isolate, y.p(), Object::to_number_object_direct_handle(isolate, end));
    // 6. Return ! ResolvePluralRange(pr, x, y).
    if is_nan(x.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_2_args_object_direct_handle(
                MessageTemplate::Invalid,
                isolate.factory().start_range_string(),
                x
            )
        );
    }
    if is_nan(y.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_2_args_object_direct_handle(
                MessageTemplate::Invalid,
                isolate.factory().end_range_string(),
                y
            )
        );
    }
    return_result_or_failure_2!(
        isolate,
        JSPluralRules::resolve_plural_range(
            isolate,
            DirectHandle::from_handle(plural_rules),
            Object::number_value_object(x.deref_object()),
            Object::number_value_object(y.deref_object())
        )
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelectRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_prototype_select_range(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
pub unsafe fn builtin_impl_plural_rules_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.PluralRules.supportedLocalesOf".p(),
            JSPluralRules::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    pub unsafe fn PluralRulesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_plural_rules_supported_locales_of(args, isolate).ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.collator
    pub unsafe fn CollatorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.collator
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_collator_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::Collator);
    call_or_construct_constructor_js_collator(args, isolate, c"Intl.Collator".p())
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
    pub unsafe fn CollatorPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_prototype_resolved_options(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_collator_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_collator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Collator.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let collator_holder = cast::<JSCollator, JSAny, _, Handle_2<JSCollator>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.collator.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_supported_locales_of(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_collator_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.Collator.supportedLocalesOf".p(),
            JSCollator::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
    pub unsafe fn CollatorPrototypeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_prototype_compare(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_collator_prototype_compare(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let method_name = c"get Intl.Collator.prototype.compare".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let collator be this value.
    // 2. If Type(collator) is not Object, throw a TypeError exception.
    // 3. If collator does not have an [[InitializedCollator]] internal slot,
    // throw a type_error exception.
    if !is_js_collator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let collator = cast::<JSCollator, JSAny, _, Handle_2<JSCollator>>(args.receiver());
    // 4. If collator.[[BoundCompare]] is undefined, then
    let bound_compare = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(collator.bound_compare().base.base),
        isolate,
    );
    if !is_undefined_object(bound_compare.deref_object()) {
        rt::dcheck!(is_js_function(bound_compare.deref_object()));
        // 5. Return collator.[[BoundCompare]].
        return bound_compare.deref_object();
    }
    let new_bound_compare_function = create_bound_function(
        isolate,
        <DirectHandle<JSObject>>::from_handle_js_collator(collator),
        builtin::CollatorInternalCompare,
        2,
    );
    // 4.c. Set collator.[[BoundCompare]] to F.
    collator.set_bound_compare(
        TaggedUnion::from_tagged(new_bound_compare_function.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // 5. Return collator.[[BoundCompare]].
    TaggedObject::from_tagged_impl(new_bound_compare_function.deref().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-collator-compare-functions
    pub unsafe fn CollatorInternalCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-collator-compare-functions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_collator_internal_compare(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_collator_internal_compare(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    // 1. Let collator be F.[[Collator]].
    // 2. Assert: Type(collator) is Object and collator has an
    // [[InitializedCollator]] internal slot.
    let collator = <DirectHandle<JSCollator>>::with_object(
        cast::<JSCollator, Object, _, Tagged<JSCollator>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
        isolate,
    );
    // 3. If x is not provided, let x be undefined.
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    // 4. If y is not provided, let y be undefined.
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    // 5. Let X be ? ToString(x).
    let mut string_x = <DirectHandle<String>>::new();
    assign_return_failure_on_exception!(isolate, string_x.p(), Object::to_string_object_direct_handle(isolate, x));
    // 6. Let Y be ? ToString(y).
    let mut string_y = <DirectHandle<String>>::new();
    assign_return_failure_on_exception!(isolate, string_y.p(), Object::to_string_object_direct_handle(isolate, y));
    // 7. Return CompareStrings(collator, X, Y).
    rt::scoped!(ManagedPtr<Collator>, icu_collator = collator.icu_collator().ptr_collator());
    rt::check!(!icu_collator.eq(Ptr::null()), v8_fatal, c"(icu_collator) != nullptr");
    let result = Intl::compare_strings(isolate, icu_collator.deref(), string_x, string_y, CompareStringsOptions::None);
    // See StringPrototypeLocaleCompareIntl: the inline fast path relies on
    // ICU's UCollationResult enum range {-1, 0, 1}.
    rt::dcheck!(result == -1 || result == 0 || result == 1);
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

/// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
pub unsafe fn builtin_impl_segment_iterator_prototype_next(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"%SegmentIterator.prototype%.next".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segment_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let segment_iterator = cast::<JSSegmentIterator, JSAny, _, Handle_2<JSSegmentIterator>>(args.receiver());
    let mut result = <DirectHandle<JSReceiver>>::new();
    if !JSSegmentIterator::next(isolate, DirectHandle::from_handle(segment_iterator)).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn SegmentIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segment_iterator_prototype_next(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter
pub unsafe fn builtin_impl_segmenter_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    disallow_call_constructor::<JSSegmenter>(args, isolate, UseCounterFeature::Segmenter, c"Intl.Segmenter".p())
}

impl CppBuiltin {
    pub unsafe fn SegmenterConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.segmenter
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_constructor(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
pub unsafe fn builtin_impl_segmenter_supported_locales_of(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let options = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    return_result_or_failure_3!(
        isolate,
        Intl::supported_locales_of(
            isolate,
            c"Intl.Segmenter.supportedLocalesOf".p(),
            JSSegmenter::get_available_locales(),
            locales,
            options
        )
    );
}

impl CppBuiltin {
    pub unsafe fn SegmenterSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_supported_locales_of(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
pub unsafe fn builtin_impl_segmenter_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segmenter(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Segmenter.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let segmenter = cast::<JSSegmenter, JSAny, _, Handle_2<JSSegmenter>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_prototype_resolved_options(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
pub unsafe fn builtin_impl_segmenter_prototype_segment(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segmenter(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.Segmenter.prototype.segment".p(),
                            AllocationType::Young,
                        ),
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
    let segmenter = cast::<JSSegmenter, JSAny, _, Handle_2<JSSegmenter>>(args.receiver());
    let input_text = args.at_or_undefined(isolate, 1);
    // 3. Let string be ? ToString(string).
    let mut string = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_2!(isolate, string.p(), Object::to_string_object_handle(isolate, input_text));
    // 4. Return ? CreateSegmentsObject(segmenter, string).
    let mut result = <DirectHandle<JSSegments>>::new();
    if !JSSegments::create(isolate, DirectHandle::from_handle(segmenter), string).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segmenter_prototype_segment(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
pub unsafe fn builtin_impl_segments_prototype_containing(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"%Segments.prototype%.containing".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segments(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let segments = cast::<JSSegments, JSAny, _, Handle_2<JSSegments>>(args.receiver());
    let index = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    // 6. Let n be ? ToInteger(index).
    let mut n = 0.0f64;
    assign_return_failure_on_exception!(isolate, n.p(), Object::integer_value_direct_handle(isolate, index));
    return_result_or_failure!(isolate, JSSegments::containing(isolate, DirectHandle::from_handle(segments), n));
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeContaining(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segments_prototype_containing(args, isolate).ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
pub unsafe fn builtin_impl_segments_prototype_iterator(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let method_name = c"%SegmentIsPrototype%[@@iterator]".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_segments(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let segments = cast::<JSSegments, JSAny, _, Handle_2<JSSegments>>(args.receiver());
    rt::scoped!(
        CppGCManagedPtr<IcuBreakIteratorWithText>,
        iterator_with_text =
            segments.icu_iterator_with_text().ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>()
    );
    let mut result = <DirectHandle<JSSegmentIterator>>::new();
    if !JSSegmentIterator::create(
        isolate,
        direct_handle_tagged(segments.raw_string(), isolate),
        iterator_with_text.arrow_mut().iterator(),
        segments.granularity(),
    )
    .to(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeIterator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_segments_prototype_iterator(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_constructor(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    call_or_construct_constructor_jsv8_break_iterator(args, isolate, c"Intl.v8BreakIterator".p())
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_resolved_options(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(
                            c"Intl.v8BreakIterator.prototype.resolvedOptions".p(),
                            AllocationType::Young,
                        ),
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
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle_2<JSV8BreakIterator>>(args.receiver());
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_resolved_options(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_adopt_text(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.v8BreakIterator.prototype.adoptText".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle_2<JSV8BreakIterator>>(args.receiver());
    let bound_adopt_text = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(break_iterator.bound_adopt_text().base.base),
        isolate,
    );
    if !is_undefined_object(bound_adopt_text.deref_object()) {
        rt::dcheck!(is_js_function(bound_adopt_text.deref_object()));
        return bound_adopt_text.deref_object();
    }
    let new_bound_adopt_text_function = create_bound_function(
        isolate,
        <DirectHandle<JSObject>>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalAdoptText,
        1,
    );
    break_iterator.set_bound_adopt_text(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_adopt_text(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_adopt_text(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let break_iterator = <DirectHandle<JSV8BreakIterator>>::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
        isolate,
    );
    let input_text = args.at_or_undefined(isolate, 1);
    let mut text = <DirectHandle<String>>::new();
    assign_return_failure_on_exception_2!(isolate, text.p(), Object::to_string_object_handle(isolate, input_text));
    JSV8BreakIterator::adopt_text(isolate, break_iterator, text);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalAdoptText(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_adopt_text(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_first(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.v8BreakIterator.prototype.first".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle_2<JSV8BreakIterator>>(args.receiver());
    let bound_first = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(break_iterator.bound_first().base.base),
        isolate,
    );
    if !is_undefined_object(bound_first.deref_object()) {
        rt::dcheck!(is_js_function(bound_first.deref_object()));
        return bound_first.deref_object();
    }
    let new_bound_first_function = create_bound_function(
        isolate,
        <DirectHandle<JSObject>>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalFirst,
        0,
    );
    break_iterator.set_bound_first(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_first(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_first(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let break_iterator = <DirectHandle<JSV8BreakIterator>>::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_first(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_next(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.v8BreakIterator.prototype.next".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle_2<JSV8BreakIterator>>(args.receiver());
    let bound_next = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(break_iterator.bound_next().base.base),
        isolate,
    );
    if !is_undefined_object(bound_next.deref_object()) {
        rt::dcheck!(is_js_function(bound_next.deref_object()));
        return bound_next.deref_object();
    }
    let new_bound_next_function = create_bound_function(
        isolate,
        <DirectHandle<JSObject>>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalNext,
        0,
    );
    break_iterator.set_bound_next(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_next(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_next(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let break_iterator = <DirectHandle<JSV8BreakIterator>>::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_next(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_current(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.v8BreakIterator.prototype.current".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle_2<JSV8BreakIterator>>(args.receiver());
    let bound_current = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(break_iterator.bound_current().base.base),
        isolate,
    );
    if !is_undefined_object(bound_current.deref_object()) {
        rt::dcheck!(is_js_function(bound_current.deref_object()));
        return bound_current.deref_object();
    }
    let new_bound_current_function = create_bound_function(
        isolate,
        <DirectHandle<JSObject>>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalCurrent,
        0,
    );
    break_iterator.set_bound_current(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_current(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_current(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let break_iterator = <DirectHandle<JSV8BreakIterator>>::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_current(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_prototype_break_type(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let method_name = c"get Intl.v8BreakIterator.prototype.breakType".p();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_jsv8_break_iterator(args.receiver().deref().base) {
        return isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_2_args_js_any_handle(
                        MessageTemplate::IncompatibleMethodReceiver,
                        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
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
    let break_iterator = cast::<JSV8BreakIterator, JSAny, _, Handle_2<JSV8BreakIterator>>(args.receiver());
    let bound_break_type = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(break_iterator.bound_break_type().base.base),
        isolate,
    );
    if !is_undefined_object(bound_break_type.deref_object()) {
        rt::dcheck!(is_js_function(bound_break_type.deref_object()));
        return bound_break_type.deref_object();
    }
    let new_bound_break_type_function = create_bound_function(
        isolate,
        <DirectHandle<JSObject>>::from_handle_jsv8_break_iterator(break_iterator),
        builtin::V8BreakIteratorInternalBreakType,
        0,
    );
    break_iterator.set_bound_break_type(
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_prototype_break_type(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_v8_break_iterator_internal_break_type(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let break_iterator = <DirectHandle<JSV8BreakIterator>>::with_object(
        cast::<JSV8BreakIterator, Object, _, Tagged<JSV8BreakIterator>>(
            context.get_no_cell(bound_function_context_slot::BOUND_FUNCTION),
        ),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_v8_break_iterator_internal_break_type(args, isolate).ptr()
    }
}
