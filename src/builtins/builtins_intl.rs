// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kIcuCollatorTag;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ctype::isalpha;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{ShouldThrow, allocation_type, kAdapt, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsJSCollator, IsJSDateTimeFormat, IsJSDateTimeFormat_Tagged_HeapObject, IsJSDisplayNames,
    IsJSDurationFormat, IsJSListFormat, IsJSLocale, IsJSNumberFormat, IsJSObject, IsJSPluralRules, IsJSReceiver,
    IsJSRelativeTimeFormat, IsJSSegmentIterator, IsJSSegmenter, IsJSSegments, IsJSV8BreakIterator, IsSeqOneByteString,
    IsString,
};
use crate::src::objects::intl_objects::{
    IcuBreakIteratorWithText, Intl, intl_bound_function_context_slot, intl_compare_strings_options,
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
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, Managed, Managed_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{IsNaN, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::option_utils::CoerceOptionsToObject;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String_};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_JSFunction_Undefined, Tagged_Union_Undefined_JSFunction};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

/// https://tc39.es/ecma262/#sec-string.prototype.touppercase
pub unsafe fn Builtin_Impl_StringPrototypeToUpperCaseIntl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if IsNullOrUndefined(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.toUpperCase".as_ptr(),
                        allocation_type::kYoung,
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
    let mut string = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, args.receiver()).internal_To_T_const_85_50569(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut result = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !Intl::ConvertToUpper(isolate, string).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToUpperCaseIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.touppercase
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringPrototypeToUpperCaseIntl(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-string.prototype.normalize
pub unsafe fn Builtin_Impl_StringPrototypeNormalizeIntl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kStringNormalize);
    if IsNullOrUndefined(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.normalize".as_ptr(),
                        allocation_type::kYoung,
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
    let mut string = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, args.receiver()).internal_To_T_const_85_50569(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let form_input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut result = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !Intl::Normalize(isolate, string, form_input).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeNormalizeIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma262/#sec-string.prototype.normalize
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringPrototypeNormalizeIntl(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sup-properties-of-the-string-prototype-object
/// https://tc39.es/ecma402/section 19.1.1.
///   String.prototype.localeCompare ( that [ , locales [ , options ] ] )
/// This implementation supersedes the definition provided in ES6.
pub unsafe fn Builtin_Impl_StringPrototypeLocaleCompareIntl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kStringLocaleCompare);
    if IsNullOrUndefined(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        *Builtin_Impl_StringPrototypeLocaleCompareIntl_kMethod.p(),
                        allocation_type::kYoung,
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
    let mut str1 = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, args.receiver()).internal_To_T_const_85_50569(&raw mut str1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut str2 = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_85_50569(&raw mut str2)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    let mut result = Intl::StringLocaleCompare(
        isolate,
        str1,
        str2,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        *Builtin_Impl_StringPrototypeLocaleCompareIntl_kMethod.p(),
    );
    if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // The localeCompare inline fast path (StringLocaleCompareIntlOp) types
    // the result as kMinusOneOrZeroOrOne; keep this in sync with ICU's
    // UCollationResult enum.
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut result)).base,
    )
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
        Builtin_Impl_StringPrototypeLocaleCompareIntl(args, isolate).base.ptr()
    }
}

pub static Builtin_Impl_StringPrototypeLocaleCompareIntl_kMethod: rt::Const<*const i8> =
    rt::Const::new(c"String.prototype.localeCompare".as_ptr());

pub unsafe fn Builtin_Impl_V8BreakIteratorSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.v8BreakIterator.supportedLocalesOf".as_ptr(),
        JSV8BreakIterator::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorSupportedLocalesOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
pub unsafe fn Builtin_Impl_NumberFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.NumberFormat.supportedLocalesOf".as_ptr(),
        JSNumberFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
pub unsafe fn Builtin_Impl_NumberFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSNumberFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let number_format = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSNumberFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let x: Handle<Object> = if args.length() >= 2 {
        args.at::<Object>(1)
    } else {
        Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::internal_nan_value_cf2f3(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>))
    };
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSNumberFormat::FormatToParts(
        isolate,
        DirectHandle::<JSNumberFormat>::internal_new_T_674_f08ef(number_format),
        x,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn DateTimeFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateTimeFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.resolvedOptions".as_ptr();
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
                        method_name,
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
    let format_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut date_time_format = DirectHandle::<JSDateTimeFormat>::new();
    let isolate_3 = isolate;
    if !JSDateTimeFormat::UnwrapDateTimeFormat(isolate, format_holder)
        .internal_To_T_const_289_0bbc7(&raw mut date_time_format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_4 = isolate;
    if !JSDateTimeFormat::ResolvedOptions(isolate, date_time_format).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_DateTimeFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.DateTimeFormat.supportedLocalesOf".as_ptr(),
        JSDateTimeFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_DateTimeFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.formatToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let date_format_holder =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    let factory = Isolate::factory(isolate);
    if !IsJSDateTimeFormat_Tagged_HeapObject(date_format_holder.internal_op_deref_const_a21ff().base) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSObject>(
                    Isolate::factory(isolate_3),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        factory as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    date_format_holder,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let dtf = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSDateTimeFormat>(
        date_format_holder,
        SourceLocation::CurrentIfDebug(),
    );
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_4 = isolate;
    if !JSDateTimeFormat::FormatToParts(
        isolate,
        DirectHandle::<JSDateTimeFormat>::internal_new_T_674_f08ef(dtf),
        x,
        false,
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// Common code for DateTimeFormatPrototypeFormatRange(|ToParts)
pub unsafe fn DateTimeFormatRange_JSArray_FormatRangeToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !IsJSDateTimeFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let dtf = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDateTimeFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let end_date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    if IsUndefined(start_date.internal_op_deref_const_1a7e3()) || IsUndefined(end_date.internal_op_deref_const_1a7e3())
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_3), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_4 = isolate;
    if !JSDateTimeFormat::FormatRangeToParts(
        isolate,
        DirectHandle::<JSDateTimeFormat>::internal_new_T_674_f08ef(dtf),
        start_date,
        end_date,
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DateTimeFormatRange_String__FormatRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    // 1. Let dtf be this value.
    // 2. Perform ? RequireInternalSlot(dtf, [[InitializedDateTimeFormat]]).
    if !IsJSDateTimeFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let dtf = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDateTimeFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let end_date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    if IsUndefined(start_date.internal_op_deref_const_1a7e3()) || IsUndefined(end_date.internal_op_deref_const_1a7e3())
    {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_3), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Return ? FormatDateTimeRange(dtf, startDate, endDate)
    // OR
    // 4. Return ? FormatDateTimeRangeToParts(dtf, startDate, endDate).
    let mut result = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !JSDateTimeFormat::FormatRange(
        isolate,
        DirectHandle::<JSDateTimeFormat>::internal_new_T_674_f08ef(dtf),
        start_date,
        end_date,
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_DateTimeFormatPrototypeFormatRange(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatPrototypeFormatRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.formatRange".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    DateTimeFormatRange_String__FormatRange(args, isolate, method_name)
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
        Builtin_Impl_DateTimeFormatPrototypeFormatRangeToParts(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatPrototypeFormatRangeToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.DateTimeFormat.prototype.formatRangeToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    DateTimeFormatRange_JSArray_FormatRangeToParts(args, isolate, method_name)
}

pub unsafe fn CreateBoundFunction(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    builtin: Builtin,
    len: i32,
) -> DirectHandle<JSFunction> {
    let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
        Context::native_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    let context = Factory::NewBuiltinContext(
        Isolate::factory(isolate),
        native_context,
        intl_bound_function_context_slot::kLength,
    );
    Context::SetNoCell(
        context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        intl_bound_function_context_slot::kBoundFunction,
        Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    let info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin,
        len,
        kAdapt,
        function_kind::kNormalFunction,
    ));
    {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(t_1, isolate, info, context);
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
            Factory_JSFunctionBuilder::set_map(
                t_1,
                DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_without_prototype_map(isolate)),
            ),
        ))
    }
}

/// *
/// Common code shared between DateTimeFormatConstructor and
/// NumberFormatConstructor
pub unsafe fn LegacyFormatConstructor_JSDateTimeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    constructor: DirectHandle<JSAny>,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be NewTarget.
    let new_target: DirectHandle<JSReceiver> =
        if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSFunction>(args.target())
        } else {
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                HeapObject,
                JSReceiver,
            >(
                args.new_target(), SourceLocation::CurrentIfDebug()
            ))
        };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = DirectHandle::<Map>::new();
    let isolate_2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = DirectHandle::<JSDateTimeFormat>::new();
    let isolate_3 = isolate;
    if !JSDateTimeFormat::New(isolate, map, locales, options, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 4. Let this be the this value.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.receiver());
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle::<Object>::new();
        let isolate_4 = isolate;
        if !Object::OrdinaryHasInstance(isolate, constructor, receiver)
            .internal_To_T_const_85_50569(&raw mut ordinary_has_instance_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        if Object::BooleanValue::<Isolate>(ordinary_has_instance_obj.internal_op_deref_const_1a7e3(), isolate) {
            if !IsJSReceiver(receiver.internal_op_deref_const_8c205().base) {
                let isolate_5 = isolate;
                return Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSAny>(
                            Isolate::factory(isolate_5),
                            message_template::kIncompatibleMethodReceiver,
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                method_name,
                                allocation_type::kYoung,
                            ),
                            receiver,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            let rec = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            );
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut desc, DirectHandle::<JSAny>::new_T_669::<JSDateTimeFormat>(format));
            PropertyDescriptor::set_writable(&raw mut desc, false);
            PropertyDescriptor::set_enumerable(&raw mut desc, false);
            PropertyDescriptor::set_configurable(&raw mut desc, false);
            let success = JSReceiver::DefineOwnProperty(
                isolate,
                rec,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_intl_fallback_symbol_4596a(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut desc,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            );
            if success.v8_IsEmpty_const_ccf13() {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const success), V8_Fatal, c"success.FromJust()");
            // b. b. Return this.
            return receiver.internal_op_deref_const_8c205().base;
        }
    }
    // 6. Return format.
    Tagged_Object::new_TaggedImpl_1_usize(format.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn LegacyFormatConstructor_JSNumberFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    constructor: DirectHandle<JSAny>,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be NewTarget.
    let new_target: DirectHandle<JSReceiver> =
        if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSFunction>(args.target())
        } else {
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                HeapObject,
                JSReceiver,
            >(
                args.new_target(), SourceLocation::CurrentIfDebug()
            ))
        };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = DirectHandle::<Map>::new();
    let isolate_2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = DirectHandle::<JSNumberFormat>::new();
    let isolate_3 = isolate;
    if !JSNumberFormat::New(isolate, map, locales, options, method_name).internal_To_T_const_289_0bbc7(&raw mut format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 4. Let this be the this value.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.receiver());
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle::<Object>::new();
        let isolate_4 = isolate;
        if !Object::OrdinaryHasInstance(isolate, constructor, receiver)
            .internal_To_T_const_85_50569(&raw mut ordinary_has_instance_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        if Object::BooleanValue::<Isolate>(ordinary_has_instance_obj.internal_op_deref_const_1a7e3(), isolate) {
            if !IsJSReceiver(receiver.internal_op_deref_const_8c205().base) {
                let isolate_5 = isolate;
                return Isolate::Throw(
                    isolate_5,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSAny>(
                            Isolate::factory(isolate_5),
                            message_template::kIncompatibleMethodReceiver,
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                method_name,
                                allocation_type::kYoung,
                            ),
                            receiver,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            let rec = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            );
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut desc, DirectHandle::<JSAny>::new_T_669::<JSNumberFormat>(format));
            PropertyDescriptor::set_writable(&raw mut desc, false);
            PropertyDescriptor::set_enumerable(&raw mut desc, false);
            PropertyDescriptor::set_configurable(&raw mut desc, false);
            let success = JSReceiver::DefineOwnProperty(
                isolate,
                rec,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_intl_fallback_symbol_4596a(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut desc,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            );
            if success.v8_IsEmpty_const_ccf13() {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const success), V8_Fatal, c"success.FromJust()");
            // b. b. Return this.
            return receiver.internal_op_deref_const_8c205().base;
        }
    }
    // 6. Return format.
    Tagged_Object::new_TaggedImpl_1_usize(format.internal_op_deref_const_6bcd5().base.base)
}

/// *
/// Common code shared by ListFormat, RelativeTimeFormat, PluralRules, and
/// Segmenter
pub unsafe fn DisallowCallConstructor_JSDisplayNames(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<JSDisplayNames>::new();
    let isolate_4 = isolate;
    if !JSDisplayNames::New(isolate, map, locales, options, method_name).internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DisallowCallConstructor_JSDurationFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<JSDurationFormat>::new();
    let isolate_4 = isolate;
    if !JSDurationFormat::New(isolate, map, locales, options, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DisallowCallConstructor_JSListFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<JSListFormat>::new();
    let isolate_4 = isolate;
    if !JSListFormat::New(isolate, map, locales, options, method_name).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DisallowCallConstructor_JSPluralRules(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<JSPluralRules>::new();
    let isolate_4 = isolate;
    if !JSPluralRules::New(isolate, map, locales, options, method_name).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DisallowCallConstructor_JSRelativeTimeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<JSRelativeTimeFormat>::new();
    let isolate_4 = isolate;
    if !JSRelativeTimeFormat::New(isolate, map, locales, options, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DisallowCallConstructor_JSSegmenter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle::<Map>::new();
    // 2. Let result be OrdinaryCreateFromConstructor(NewTarget,
    //    "%<T>Prototype%").
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 3. Return New<T>(t, locales, options).
    let mut result = DirectHandle::<JSSegmenter>::new();
    let isolate_4 = isolate;
    if !JSSegmenter::New(isolate, map, locales, options, method_name).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// *
/// Common code shared by Collator and V8BreakIterator
pub unsafe fn CallOrConstructConstructor_JSCollator(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    let new_target: DirectHandle<JSReceiver> =
        if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSFunction>(args.target())
        } else {
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                HeapObject,
                JSReceiver,
            >(
                args.new_target(), SourceLocation::CurrentIfDebug()
            ))
        };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    let isolate_2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = Handle::<JSCollator>::new();
    let isolate_3 = isolate;
    if !JSCollator::New(isolate, map, locales, options, method_name).internal_To_T_const_80_722a3(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn CallOrConstructConstructor_JSV8BreakIterator(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    let new_target: DirectHandle<JSReceiver> =
        if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSFunction>(args.target())
        } else {
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                HeapObject,
                JSReceiver,
            >(
                args.new_target(), SourceLocation::CurrentIfDebug()
            ))
        };
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    let isolate_2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<JSV8BreakIterator>::new();
    let isolate_3 = isolate;
    if !JSV8BreakIterator::New(isolate, map, locales, options, method_name)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    // Intl.DisplayNames

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn DisplayNamesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Intl.DisplayNames

        // https://tc39.es/ecma402/#sec-Intl.DisplayNames
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisplayNamesConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisallowCallConstructor_JSDisplayNames(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kDisplayNames,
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
        Builtin_Impl_DisplayNamesPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDisplayNames(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DisplayNames.prototype.resolvedOptions".as_ptr(),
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
    let holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDisplayNames>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSDisplayNames::ResolvedOptions(isolate, DirectHandle::<JSDisplayNames>::internal_new_T_674_f08ef(holder))
            .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_DisplayNamesSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.DisplayNames.supportedLocalesOf".as_ptr(),
        JSDisplayNames::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn DisplayNamesPrototypeOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisplayNamesPrototypeOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesPrototypeOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDisplayNames(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DisplayNames.prototype.of".as_ptr(),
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
    let holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDisplayNames>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let code_obj = args.atOrUndefined(isolate, 1);
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !JSDisplayNames::Of(isolate, DirectHandle::<JSDisplayNames>::internal_new_T_674_f08ef(holder), code_obj)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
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
        Builtin_Impl_DurationFormatConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisallowCallConstructor_JSDurationFormat(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kDurationFormat,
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
        Builtin_Impl_DurationFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDurationFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DurationFormat.prototype.resolvedOptions".as_ptr(),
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
    let holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDurationFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSDurationFormat::ResolvedOptions(isolate, DirectHandle::<JSDurationFormat>::internal_new_T_674_f08ef(holder))
            .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_DurationFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.DurationFormat.supportedLocalesOf".as_ptr(),
        JSDurationFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_DurationFormatPrototypeFormat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatPrototypeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDurationFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DurationFormat.prototype.format".as_ptr(),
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
    let holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDurationFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let value = args.atOrUndefined(isolate, 1);
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSDurationFormat::Format(
        isolate,
        DirectHandle::<JSDurationFormat>::internal_new_T_674_f08ef(holder),
        DirectHandle::<Object>::internal_new_T_674_f08ef(value),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_DurationFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDurationFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.DurationFormat.prototype.formatToParts".as_ptr(),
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
    let holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDurationFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let value = args.atOrUndefined(isolate, 1);
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSDurationFormat::FormatToParts(
        isolate,
        DirectHandle::<JSDurationFormat>::internal_new_T_674_f08ef(holder),
        DirectHandle::<Object>::internal_new_T_674_f08ef(value),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

//
// Intl.NumberFormat
//

//
// Intl.NumberFormat
//

/// https://tc39.es/ecma402/#sec-intl.numberformat
pub unsafe fn Builtin_Impl_NumberFormatConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    LegacyFormatConstructor_JSNumberFormat(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kNumberFormat,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSFunction>(Isolate::intl_number_format_function(isolate)),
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
        Builtin_Impl_NumberFormatConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
pub unsafe fn Builtin_Impl_NumberFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.resolvedOptions".as_ptr();
    // 1. Let nf be the this value.
    // 2. If Type(nf) is not Object, throw a TypeError exception.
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
                        method_name,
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
    let number_format_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let nf be ? UnwrapNumberFormat(nf)
    let mut number_format = DirectHandle::<JSNumberFormat>::new();
    let isolate_3 = isolate;
    if !JSNumberFormat::UnwrapNumberFormat(
        isolate,
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(number_format_holder),
    )
    .internal_To_T_const_289_0bbc7(&raw mut number_format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        JSNumberFormat::ResolvedOptions(isolate, number_format).internal_op_deref_const_6bcd5().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
pub unsafe fn Builtin_Impl_NumberFormatPrototypeFormatNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.NumberFormat.prototype.format".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let nf be the this value.
    // 2. If Type(nf) is not Object, throw a TypeError exception.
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
                        method_name,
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
    let receiver = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let nf be ? UnwrapNumberFormat(nf).
    let mut number_format = DirectHandle::<JSNumberFormat>::new();
    let isolate_3 = isolate;
    if !JSNumberFormat::UnwrapNumberFormat(isolate, DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(receiver))
        .internal_To_T_const_289_0bbc7(&raw mut number_format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let bound_format = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSNumberFormat::bound_format(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    // 4. If nf.[[BoundFormat]] is undefined, then
    if !IsUndefined(bound_format.internal_op_deref_const_1a7e3()) {
        // 5. Return nf.[[BoundFormat]].
        return bound_format.internal_op_deref_const_1a7e3();
    }
    let new_bound_format_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSNumberFormat>(number_format),
        builtin::NumberFormatInternalFormatNumber,
        1,
    );
    // 4. c. Set nf.[[BoundFormat]] to F.
    JSNumberFormat::set_bound_format(
        number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_JSFunction_Undefined::internal_new_T_674_418ab::<JSFunction>(
            new_bound_format_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 5. Return nf.[[BoundFormat]].
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_format_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatNumber(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-number-format-functions
pub unsafe fn Builtin_Impl_NumberFormatInternalFormatNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    // 1. Let nf be F.[[NumberFormat]].
    // 2. Assert: Type(nf) is Object and nf has an
    //    [[InitializedNumberFormat]] internal slot.
    let number_format = DirectHandle::<JSNumberFormat>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSNumberFormat>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // 3. If value is not provided, let value be undefined.
    let value = args.atOrUndefined(isolate, 1);
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !JSNumberFormat::NumberFormatFunction(isolate, number_format, value)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatInternalFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-number-format-functions
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatInternalFormatNumber(args, isolate).base.ptr()
    }
}

/// Common code for NumberFormatPrototypeFormatRange(|ToParts)
pub unsafe fn NumberFormatRange_JSArray_415b(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !IsJSNumberFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let nf = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSNumberFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let start = args.atOrUndefined(isolate, 1);
    let end = args.atOrUndefined(isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if IsUndefined(start.internal_op_deref_const_2e33d()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate_3),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<6>(
                        factory,
                        c"start".as_ptr() as *const [i8; 6],
                        allocation_type::kYoung,
                    ),
                    start,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsUndefined(end.internal_op_deref_const_2e33d()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate_4),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<4>(
                        factory,
                        c"end".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    end,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_5 = isolate;
    if !JSNumberFormat::FormatNumericRangeToParts(
        isolate,
        DirectHandle::<JSNumberFormat>::internal_new_T_674_f08ef(nf),
        start,
        end,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn NumberFormatRange_String__FormatNumericRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    // 1. Let nf be this value.
    // 2. Perform ? RequireInternalSlot(nf, [[InitializedNumberFormat]]).
    if !IsJSNumberFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let nf = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSNumberFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let start = args.atOrUndefined(isolate, 1);
    let end = args.atOrUndefined(isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if IsUndefined(start.internal_op_deref_const_2e33d()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate_3),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<6>(
                        factory,
                        c"start".as_ptr() as *const [i8; 6],
                        allocation_type::kYoung,
                    ),
                    start,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsUndefined(end.internal_op_deref_const_2e33d()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate_4),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<4>(
                        factory,
                        c"end".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    end,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_5 = isolate;
    if !JSNumberFormat::FormatNumericRange(
        isolate,
        DirectHandle::<JSNumberFormat>::internal_new_T_674_f08ef(nf),
        start,
        end,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
pub unsafe fn Builtin_Impl_NumberFormatPrototypeFormatRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatRange".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    NumberFormatRange_String__FormatNumericRange(args, isolate, method_name)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatRange(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
pub unsafe fn Builtin_Impl_NumberFormatPrototypeFormatRangeToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatRangeToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    NumberFormatRange_JSArray_415b(args, isolate, method_name)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatRangeToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatRangeToParts(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat
    pub unsafe fn DateTimeFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.datetimeformat
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateTimeFormatConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    LegacyFormatConstructor_JSDateTimeFormat(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kDateTimeFormat,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSFunction>(Isolate::intl_date_time_format_function(isolate)),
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
        Builtin_Impl_DateTimeFormatPrototypeFormat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatPrototypeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.DateTimeFormat.prototype.format".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let dtf be this value.
    // 2. If Type(dtf) is not Object, throw a TypeError exception.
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
                        method_name,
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
    let receiver = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut format = DirectHandle::<JSDateTimeFormat>::new();
    let isolate_3 = isolate;
    if !JSDateTimeFormat::UnwrapDateTimeFormat(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut format) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let bound_format = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSDateTimeFormat::bound_format(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    // 4. If dtf.[[BoundFormat]] is undefined, then
    if !IsUndefined(bound_format.internal_op_deref_const_1a7e3()) {
        // 5. Return dtf.[[BoundFormat]].
        return bound_format.internal_op_deref_const_1a7e3();
    }
    let new_bound_format_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSDateTimeFormat>(format),
        builtin::DateTimeFormatInternalFormat,
        1,
    );
    // 4.c. Set dtf.[[BoundFormat]] to F.
    JSDateTimeFormat::set_bound_format(
        format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_JSFunction_Undefined::internal_new_T_674_418ab::<JSFunction>(
            new_bound_format_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 5. Return dtf.[[BoundFormat]].
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_format_function.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_DateTimeFormatInternalFormat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatInternalFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    // 1. Let dtf be F.[[DateTimeFormat]].
    // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
    // internal slot.
    let date_format_holder = DirectHandle::<JSDateTimeFormat>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSDateTimeFormat>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !JSDateTimeFormat::DateTimeFormat(isolate, date_format_holder, date, c"DateTime Format Functions".as_ptr())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// https://tc39.es/ecma402/#sec-intl.getcanonicallocales
pub unsafe fn Builtin_Impl_IntlGetCanonicalLocales(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_2 = isolate;
    if !Intl::GetCanonicalLocales(isolate, locales).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn IntlGetCanonicalLocales(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.getcanonicallocales
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_IntlGetCanonicalLocales(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.supportedvaluesof
pub unsafe fn Builtin_Impl_IntlSupportedValuesOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedValuesOf(isolate, locales).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn IntlSupportedValuesOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.supportedvaluesof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_IntlSupportedValuesOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl-listformat-constructor
pub unsafe fn Builtin_Impl_ListFormatConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisallowCallConstructor_JSListFormat(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kListFormat,
        c"Intl.ListFormat".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn ListFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl-listformat-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ListFormatConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.listformat.prototype.resolvedoptions
pub unsafe fn Builtin_Impl_ListFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSListFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.ListFormat.prototype.resolvedOptions".as_ptr(),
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
    let format_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSListFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSListFormat::ResolvedOptions(isolate, DirectHandle::<JSListFormat>::internal_new_T_674_f08ef(format_holder))
            .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_ListFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
pub unsafe fn Builtin_Impl_ListFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.ListFormat.supportedLocalesOf".as_ptr(),
        JSListFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn ListFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.ListFormat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ListFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

//
// Intl.Locale implementation
//

//
// Intl.Locale implementation
//

/// https://tc39.es/ecma402/#sec-intl-locale-constructor
pub unsafe fn Builtin_Impl_LocaleConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocale);
    let method_name: *const i8 = c"Intl.Locale".as_ptr();
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        // [[Call]]
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kConstructorNotFunction,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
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
    // [[Construct]]
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let tag = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut map = DirectHandle::<Map>::new();
    // 6. Let locale be ? OrdinaryCreateFromConstructor(NewTarget,
    // %LocalePrototype%, internalSlotsList).
    let isolate_3 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_85_50569(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 7. If Type(tag) is not String or Object, throw a TypeError exception.
    if !IsString(tag.internal_op_deref_const_1a7e3()) && !IsJSReceiver(tag.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_4), message_template::kLocaleNotEmpty)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut locale_string = DirectHandle::<String_>::new();
    // 8. If Type(tag) is Object and tag has an [[InitializedLocale]] internal
    // slot, then
    if IsJSLocale(tag.internal_op_deref_const_1a7e3()) {
        // a. Let tag be tag.[[Locale]].
        locale_string = JSLocale::ToString_Isolate_ptr(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSLocale>(tag, SourceLocation::CurrentIfDebug()),
        );
    } else {
        // 9. Else,
        // a. Let tag be ? ToString(tag).
        let isolate_5 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, tag).internal_To_T_const_289_0bbc7(&raw mut locale_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
    }
    // 10. Set options to ? CoerceOptionsToObject(options).
    let mut options_object = DirectHandle::<JSReceiver>::new();
    let isolate_6 = isolate;
    if !CoerceOptionsToObject(isolate, options, method_name).internal_To_T_const_289_0bbc7(&raw mut options_object) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<JSLocale>::new();
    let isolate_7 = isolate;
    if !JSLocale::New(isolate, map, locale_string, options_object).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocaleConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Intl.Locale implementation
        //

        // https://tc39.es/ecma402/#sec-intl-locale-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocaleConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
pub unsafe fn Builtin_Impl_LocalePrototypeMaximize(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.maximize".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSLocale>::new();
    let isolate_3 = isolate;
    if !JSLocale::Maximize(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMaximize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeMaximize(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
pub unsafe fn Builtin_Impl_LocalePrototypeMinimize(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.minimize".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSLocale>::new();
    let isolate_3 = isolate;
    if !JSLocale::Minimize(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMinimize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.minimize
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeMinimize(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
pub unsafe fn Builtin_Impl_LocalePrototypeGetCalendars(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getCalendars".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetCalendars(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCalendars(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCalendars
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetCalendars(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
pub unsafe fn Builtin_Impl_LocalePrototypeGetCollations(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getCollations".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetCollations(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCollations(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getCollations
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetCollations(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
pub unsafe fn Builtin_Impl_LocalePrototypeGetHourCycles(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getHourCycles".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetHourCycles(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetHourCycles(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getHourCycles
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetHourCycles(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
pub unsafe fn Builtin_Impl_LocalePrototypeGetNumberingSystems(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getNumberingSystems".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetNumberingSystems(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetNumberingSystems(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getNumberingSystems
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetNumberingSystems(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
pub unsafe fn Builtin_Impl_LocalePrototypeGetTextInfo(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getTextInfo".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetTextInfo(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTextInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTextInfo
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetTextInfo(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
pub unsafe fn Builtin_Impl_LocalePrototypeGetTimeZones(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getTimeZones".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetTimeZones(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTimeZones(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getTimeZones
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetTimeZones(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
pub unsafe fn Builtin_Impl_LocalePrototypeGetWeekInfo(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.getWeekInfo".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_3 = isolate;
    if !JSLocale::GetWeekInfo(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetWeekInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.getWeekInfo
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetWeekInfo(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
pub unsafe fn Builtin_Impl_RelativeTimeFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.RelativeTimeFormat.supportedLocalesOf".as_ptr(),
        JSRelativeTimeFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
pub unsafe fn Builtin_Impl_RelativeTimeFormatPrototypeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let relativeTimeFormat be the this value.
    // 2. If Type(relativeTimeFormat) is not Object or relativeTimeFormat does not
    //    have an [[InitializedRelativeTimeFormat]] internal slot whose value is
    //    true, throw a TypeError exception.
    if !IsJSRelativeTimeFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.RelativeTimeFormat.prototype.format".as_ptr(),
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
    let format_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSRelativeTimeFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let value_obj = args.atOrUndefined(isolate, 1);
    let unit_obj = args.atOrUndefined(isolate, 2);
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSRelativeTimeFormat::Format(
        isolate,
        value_obj,
        unit_obj,
        DirectHandle::<JSRelativeTimeFormat>::internal_new_T_674_f08ef(format_holder),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.format
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatPrototypeFormat(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
pub unsafe fn Builtin_Impl_RelativeTimeFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let relativeTimeFormat be the this value.
    // 2. If Type(relativeTimeFormat) is not Object or relativeTimeFormat does not
    //    have an [[InitializedRelativeTimeFormat]] internal slot whose value is
    //    true, throw a TypeError exception.
    if !IsJSRelativeTimeFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.RelativeTimeFormat.prototype.formatToParts".as_ptr(),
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
    let format_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSRelativeTimeFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let value_obj = args.atOrUndefined(isolate, 1);
    let unit_obj = args.atOrUndefined(isolate, 2);
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_3 = isolate;
    if !JSRelativeTimeFormat::FormatToParts(
        isolate,
        value_obj,
        unit_obj,
        DirectHandle::<JSRelativeTimeFormat>::internal_new_T_674_f08ef(format_holder),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.formatToParts
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
pub unsafe fn Builtin_Impl_LocalePrototypeLanguage(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // CHECK_RECEIVER will case locale_holder to JSLocale.
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.language".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Language(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeLanguage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.language
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeLanguage(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
pub unsafe fn Builtin_Impl_LocalePrototypeScript(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.script".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Script(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeScript(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.script
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeScript(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
pub unsafe fn Builtin_Impl_LocalePrototypeRegion(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.region".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Region(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeRegion(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.region
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeRegion(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
pub unsafe fn Builtin_Impl_LocalePrototypeVariants(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.variants".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Variants(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeVariants(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.variants
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeVariants(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
pub unsafe fn Builtin_Impl_LocalePrototypeBaseName(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.baseName".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSLocale::BaseName(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeBaseName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.baseName
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeBaseName(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
pub unsafe fn Builtin_Impl_LocalePrototypeCalendar(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.calendar".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Calendar(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCalendar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.calendar
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeCalendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
pub unsafe fn Builtin_Impl_LocalePrototypeCaseFirst(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.caseFirst".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::CaseFirst(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCaseFirst(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.caseFirst
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeCaseFirst(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
pub unsafe fn Builtin_Impl_LocalePrototypeCollation(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.collation".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Collation(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCollation(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.collation
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeCollation(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
pub unsafe fn Builtin_Impl_LocalePrototypeFirstDayOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.firstDayOfWeek".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::FirstDayOfWeek(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeFirstDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.firstDayOfWeek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeFirstDayOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
pub unsafe fn Builtin_Impl_LocalePrototypeHourCycle(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.hourCycle".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::HourCycle(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeHourCycle(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.hourCycle
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeHourCycle(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
pub unsafe fn Builtin_Impl_LocalePrototypeNumeric(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.numeric".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::Numeric(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numeric
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeNumeric(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
pub unsafe fn Builtin_Impl_LocalePrototypeNumberingSystem(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.numberingSystem".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    JSLocale::NumberingSystem(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumberingSystem(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.numberingSystem
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeNumberingSystem(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
pub unsafe fn Builtin_Impl_LocalePrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Locale.prototype.toString".as_ptr(),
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
    let locale =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSLocale>(args.receiver(), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSLocale::ToString_Isolate_ptr(isolate, DirectHandle::<JSLocale>::internal_new_T_674_f08ef(locale))
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.toString
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.constructor
pub unsafe fn Builtin_Impl_RelativeTimeFormatConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisallowCallConstructor_JSRelativeTimeFormat(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kRelativeTimeFormat,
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
        Builtin_Impl_RelativeTimeFormatConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.RelativeTimeFormat.prototype.resolvedOptions
pub unsafe fn Builtin_Impl_RelativeTimeFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSRelativeTimeFormat(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.RelativeTimeFormat.prototype.resolvedOptions".as_ptr(),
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
    let format_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSRelativeTimeFormat>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSRelativeTimeFormat::ResolvedOptions(
            isolate,
            DirectHandle::<JSRelativeTimeFormat>::internal_new_T_674_f08ef(format_holder),
        )
        .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_RelativeTimeFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn IsFastLocale(maybe_locale: Tagged_Object) -> bool {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    if !IsSeqOneByteString(maybe_locale) {
        return false;
    }
    let locale = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SeqOneByteString>(
        maybe_locale,
        SourceLocation::CurrentIfDebug(),
    );
    let chars = SeqOneByteString::GetChars(locale.op_arrow(), no_gc);
    if String_::length(locale.op_arrow() as *const String_) < 2
        || isalpha(*chars.add(0) as i32) == 0
        || isalpha(*chars.add(1) as i32) == 0
    {
        return false;
    }
    if String_::length(locale.op_arrow() as *const String_) != 2
        && (String_::length(locale.op_arrow() as *const String_) != 5
            || *chars.add(2) != b'-'
            || isalpha(*chars.add(3) as i32) == 0
            || isalpha(*chars.add(4) as i32) == 0)
    {
        return false;
    }
    let first = (*chars.add(0) | 0x20) as i8;
    let second = (*chars.add(1) | 0x20) as i8;
    let mut language: [i8; 2] = [first, second];
    !Intl::LocaleRequiresSpecialCaseMapping(basic_string_view::<i8, char_traits_i8>::new_T(
        &raw mut language as *const i8,
        rt::len(&raw const language),
    ))
}

/// https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
pub unsafe fn Builtin_Impl_StringPrototypeToLocaleUpperCase(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_locale = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if IsNullOrUndefined(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"String.prototype.toLocaleUpperCase".as_ptr(),
                        allocation_type::kYoung,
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
    let mut string = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, args.receiver()).internal_To_T_const_85_50569(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let can_use_fast_path: bool = if IsUndefined(maybe_locale.internal_op_deref_const_1a7e3()) {
        !Isolate::DefaultLocaleMayRequireSpecialCaseMapping(isolate)
    } else {
        IsFastLocale(maybe_locale.internal_op_deref_const_1a7e3())
    };
    if can_use_fast_path {
        string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        let mut result = DirectHandle::<String_>::new();
        let isolate_4 = isolate;
        if !Intl::ConvertToUpper(isolate, string).internal_To_T_const_289_0bbc7(&raw mut result) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
    } else {
        let mut result_2 = DirectHandle::<String_>::new();
        let isolate_5 = isolate;
        if !Intl::StringLocaleConvertCase(isolate, string, true, maybe_locale)
            .internal_To_T_const_289_0bbc7(&raw mut result_2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result_2.internal_op_deref_const_6bcd5().base.base)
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
        Builtin_Impl_StringPrototypeToLocaleUpperCase(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules
pub unsafe fn Builtin_Impl_PluralRulesConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisallowCallConstructor_JSPluralRules(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kPluralRules,
        c"Intl.PluralRules".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn PluralRulesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
pub unsafe fn Builtin_Impl_PluralRulesPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSPluralRules(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.PluralRules.prototype.resolvedOptions".as_ptr(),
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
    let plural_rules_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSPluralRules>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSPluralRules::ResolvedOptions(
            isolate,
            DirectHandle::<JSPluralRules>::internal_new_T_674_f08ef(plural_rules_holder),
        )
        .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_PluralRulesPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
pub unsafe fn Builtin_Impl_PluralRulesPrototypeSelect(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. 1. Let pr be the this value.
    // 2. Perform ? RequireInternalSlot(pr, [[InitializedPluralRules]]).
    if !IsJSPluralRules(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.PluralRules.prototype.select".as_ptr(),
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
    let plural_rules = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSPluralRules>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. Let n be ? ToNumber(value).
    let mut number = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, number).internal_To_T_const_289_76f8d::<Object>(&raw mut number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let number_double = Object::NumberValue_Tagged_Object(number.internal_op_deref_const_1a7e3());
    // 4. Return ! ResolvePlural(pr, n).
    let mut result = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !JSPluralRules::ResolvePlural(
        isolate,
        DirectHandle::<JSPluralRules>::internal_new_T_674_f08ef(plural_rules),
        number_double,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelect(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesPrototypeSelect(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
pub unsafe fn Builtin_Impl_PluralRulesPrototypeSelectRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let pr be the this value.
    // 2. Perform ? RequireInternalSlot(pr, [[InitializedPluralRules]]).
    if !IsJSPluralRules(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.PluralRules.prototype.selectRange".as_ptr(),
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
    let plural_rules = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSPluralRules>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    let start = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let end = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    if IsUndefined(start.internal_op_deref_const_1a7e3()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<InternalizedString>(
                    Isolate::factory(isolate_3),
                    message_template::kInvalid,
                    FactoryBase::<Factory>::internal_startRange_string_bb1cf(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    start,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsUndefined(end.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<InternalizedString>(
                    Isolate::factory(isolate_4),
                    message_template::kInvalid,
                    FactoryBase::<Factory>::internal_endRange_string_e6bba(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    end,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let x be ? ToNumber(start).
    let mut x = DirectHandle::<Object>::new();
    let isolate_5 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, start).internal_To_T_const_289_76f8d::<Object>(&raw mut x) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
        );
    }
    // 5. Let y be ? ToNumber(end).
    let mut y = DirectHandle::<Object>::new();
    let isolate_6 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, end).internal_To_T_const_289_76f8d::<Object>(&raw mut y) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
        );
    }
    // 6. Return ! ResolvePluralRange(pr, x, y).
    if IsNaN(x.internal_op_deref_const_1a7e3()) {
        let isolate_7 = isolate;
        return Isolate::Throw(
            isolate_7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_3487(
                    Isolate::factory(isolate_7),
                    message_template::kInvalid,
                    FactoryBase::<Factory>::internal_startRange_string_bb1cf(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    x,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsNaN(y.internal_op_deref_const_1a7e3()) {
        let isolate_8 = isolate;
        return Isolate::Throw(
            isolate_8,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_3487(
                    Isolate::factory(isolate_8),
                    message_template::kInvalid,
                    FactoryBase::<Factory>::internal_endRange_string_e6bba(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    y,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_9 = isolate;
    if !JSPluralRules::ResolvePluralRange(
        isolate,
        DirectHandle::<JSPluralRules>::internal_new_T_674_f08ef(plural_rules),
        Object::NumberValue_Tagged_Object(x.internal_op_deref_const_1a7e3()),
        Object::NumberValue_Tagged_Object(y.internal_op_deref_const_1a7e3()),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelectRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesPrototypeSelectRange(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
pub unsafe fn Builtin_Impl_PluralRulesSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.PluralRules.supportedLocalesOf".as_ptr(),
        JSPluralRules::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn PluralRulesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesSupportedLocalesOf(args, isolate).base.ptr()
    }

    /// https://tc39.es/ecma402/#sec-intl.collator
    pub unsafe fn CollatorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kCollator);
    CallOrConstructConstructor_JSCollator(args, isolate, c"Intl.Collator".as_ptr())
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
        Builtin_Impl_CollatorPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSCollator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Collator.prototype.resolvedOptions".as_ptr(),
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
    let collator_holder = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSCollator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSCollator::ResolvedOptions(isolate, DirectHandle::<JSCollator>::internal_new_T_674_f08ef(collator_holder))
            .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_CollatorSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorSupportedLocalesOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.Collator.supportedLocalesOf".as_ptr(),
        JSCollator::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
    pub unsafe fn CollatorPrototypeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorPrototypeCompare(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorPrototypeCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.Collator.prototype.compare".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // 1. Let collator be this value.
    // 2. If Type(collator) is not Object, throw a TypeError exception.
    // 3. If collator does not have an [[InitializedCollator]] internal slot,
    // throw a TypeError exception.
    if !IsJSCollator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let collator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSCollator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    // 4. If collator.[[BoundCompare]] is undefined, then
    let bound_compare = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSCollator::bound_compare(collator.internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_compare.internal_op_deref_const_1a7e3()) {
        // 5. Return collator.[[BoundCompare]].
        return bound_compare.internal_op_deref_const_1a7e3();
    }
    let new_bound_compare_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSCollator>(collator),
        builtin::CollatorInternalCompare,
        2,
    );
    // 4.c. Set collator.[[BoundCompare]] to F.
    JSCollator::set_bound_compare(
        collator.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Undefined_JSFunction::internal_new_T_674_418ab::<JSFunction>(
            new_bound_compare_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // 5. Return collator.[[BoundCompare]].
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_compare_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sec-collator-compare-functions
    pub unsafe fn CollatorInternalCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-collator-compare-functions
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorInternalCompare(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorInternalCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    // 1. Let collator be F.[[Collator]].
    // 2. Assert: Type(collator) is Object and collator has an
    // [[InitializedCollator]] internal slot.
    let collator = DirectHandle::<JSCollator>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSCollator>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // 3. If x is not provided, let x be undefined.
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    // 4. If y is not provided, let y be undefined.
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    // 5. Let X be ? ToString(x).
    let mut string_x = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, x).internal_To_T_const_289_0bbc7(&raw mut string_x) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // 6. Let Y be ? ToString(y).
    let mut string_y = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, y).internal_To_T_const_289_0bbc7(&raw mut string_y) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 7. Return CompareStrings(collator, X, Y).
    let mut icu_collator = Managed::<Collator>::ptr::<{ kIcuCollatorTag }>(
        JSCollator::icu_collator(collator.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    );
    let _icu_collator = rt::guard(&raw mut icu_collator);
    rt::check!(
        !Managed_Ptr::<Collator>::op_eq(&raw const icu_collator, std::ptr::null_mut::<rt::c_void>()),
        V8_Fatal,
        c"(icu_collator) != nullptr"
    );
    let result = Intl::CompareStrings(
        isolate,
        Managed_Ptr::<Collator>::op_deref(&raw mut icu_collator),
        string_x,
        string_y,
        intl_compare_strings_options::kNone,
    );
    // See StringPrototypeLocaleCompareIntl: the inline fast path relies on
    // ICU's UCollationResult enum range {-1, 0, 1}.
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result).base)
}

/// https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
pub unsafe fn Builtin_Impl_SegmentIteratorPrototypeNext(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"%SegmentIterator.prototype%.next".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegmentIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let segment_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSegmentIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSReceiver>::new();
    let isolate_3 = isolate;
    if !JSSegmentIterator::Next(isolate, DirectHandle::<JSSegmentIterator>::internal_new_T_674_f08ef(segment_iterator))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmentIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentiteratorprototype%.next
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmentIteratorPrototypeNext(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter
pub unsafe fn Builtin_Impl_SegmenterConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    DisallowCallConstructor_JSSegmenter(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kSegmenter,
        c"Intl.Segmenter".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn SegmenterConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
pub unsafe fn Builtin_Impl_SegmenterSupportedLocalesOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let options = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.Segmenter.supportedLocalesOf".as_ptr(),
        JSSegmenter::GetAvailableLocales(),
        locales,
        options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmenterSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterSupportedLocalesOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
pub unsafe fn Builtin_Impl_SegmenterPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegmenter(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Segmenter.prototype.resolvedOptions".as_ptr(),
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
    let segmenter = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSegmenter>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSSegmenter::ResolvedOptions(isolate, DirectHandle::<JSSegmenter>::internal_new_T_674_f08ef(segmenter))
            .internal_op_deref_const_6bcd5()
            .base
            .base,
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
        Builtin_Impl_SegmenterPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
pub unsafe fn Builtin_Impl_SegmenterPrototypeSegment(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegmenter(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.Segmenter.prototype.segment".as_ptr(),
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
    let segmenter = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSegmenter>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let input_text = args.atOrUndefined(isolate, 1);
    // 3. Let string be ? ToString(string).
    let mut string = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Object::ToString_Object_Handle(isolate, input_text).internal_To_T_const_85_50569(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 4. Return ? CreateSegmentsObject(segmenter, string).
    let mut result = DirectHandle::<JSSegments>::new();
    let isolate_4 = isolate;
    if !JSSegments::Create(isolate, DirectHandle::<JSSegmenter>::internal_new_T_674_f08ef(segmenter), string)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterPrototypeSegment(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
pub unsafe fn Builtin_Impl_SegmentsPrototypeContaining(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let method_name: *const i8 = c"%Segments.prototype%.containing".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegments(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let segments = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSegments>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let index = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    // 6. Let n be ? ToInteger(index).
    let mut n = 0.0f64;
    let isolate_3 = isolate;
    if !Maybe::<f64>::v8_To_T_const_78c1d(&Object::IntegerValue_Object_DirectHandle(isolate, index), &raw mut n) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<Object>::new();
    let isolate_4 = isolate;
    if !JSSegments::Containing(isolate, DirectHandle::<JSSegments>::internal_new_T_674_f08ef(segments), n)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeContaining(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentsprototype%.containing
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmentsPrototypeContaining(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
pub unsafe fn Builtin_Impl_SegmentsPrototypeIterator(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let method_name: *const i8 = c"%SegmentIsPrototype%[@@iterator]".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegments(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let segments = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSSegments>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut iterator_with_text =
        CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
            { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
        >(JSSegments::icu_iterator_with_text(segments.internal_op_arrow_const_e867b().op_arrow()).op_arrow());
    let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
    let mut result = DirectHandle::<JSSegmentIterator>::new();
    let isolate_3 = isolate;
    if !JSSegmentIterator::Create(
        isolate,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
            JSSegments::raw_string(segments.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
        IcuBreakIteratorWithText::iterator(CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(
            &raw mut iterator_with_text,
        )),
        JSSegments::granularity(segments.internal_op_arrow_const_e867b().op_arrow()),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeIterator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma402/#sec-%segmentsprototype%-@@iterator
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmentsPrototypeIterator(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    CallOrConstructConstructor_JSV8BreakIterator(args, isolate, c"Intl.v8BreakIterator".as_ptr())
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSV8BreakIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Intl.v8BreakIterator.prototype.resolvedOptions".as_ptr(),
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
    let break_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSV8BreakIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSV8BreakIterator::ResolvedOptions(
            isolate,
            DirectHandle::<JSV8BreakIterator>::internal_new_T_674_f08ef(break_iterator),
        )
        .internal_op_deref_const_6bcd5()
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
        Builtin_Impl_V8BreakIteratorPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorPrototypeAdoptText(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.adoptText".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSV8BreakIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSV8BreakIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_adopt_text = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_adopt_text(break_iterator.internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_adopt_text.internal_op_deref_const_1a7e3()) {
        return bound_adopt_text.internal_op_deref_const_1a7e3();
    }
    let new_bound_adopt_text_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSV8BreakIterator>(break_iterator),
        builtin::V8BreakIteratorInternalAdoptText,
        1,
    );
    JSV8BreakIterator::set_bound_adopt_text(
        break_iterator.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Undefined_JSFunction::internal_new_T_674_418ab::<JSFunction>(
            new_bound_adopt_text_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_adopt_text_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeAdoptText(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorPrototypeAdoptText(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorInternalAdoptText(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSV8BreakIterator>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let input_text = args.atOrUndefined(isolate, 1);
    let mut text = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, input_text).internal_To_T_const_85_50569(&raw mut text) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    JSV8BreakIterator::AdoptText(isolate, break_iterator, text);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalAdoptText(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorInternalAdoptText(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorPrototypeFirst(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.first".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSV8BreakIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSV8BreakIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_first = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_first(break_iterator.internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_first.internal_op_deref_const_1a7e3()) {
        return bound_first.internal_op_deref_const_1a7e3();
    }
    let new_bound_first_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSV8BreakIterator>(break_iterator),
        builtin::V8BreakIteratorInternalFirst,
        0,
    );
    JSV8BreakIterator::set_bound_first(
        break_iterator.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Undefined_JSFunction::internal_new_T_674_418ab::<JSFunction>(
            new_bound_first_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_first_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeFirst(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorPrototypeFirst(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorInternalFirst(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSV8BreakIterator>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSV8BreakIterator::First(isolate, break_iterator).internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalFirst(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorInternalFirst(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorPrototypeNext(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.next".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSV8BreakIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSV8BreakIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_next = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_next(break_iterator.internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_next.internal_op_deref_const_1a7e3()) {
        return bound_next.internal_op_deref_const_1a7e3();
    }
    let new_bound_next_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSV8BreakIterator>(break_iterator),
        builtin::V8BreakIteratorInternalNext,
        0,
    );
    JSV8BreakIterator::set_bound_next(
        break_iterator.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Undefined_JSFunction::internal_new_T_674_418ab::<JSFunction>(
            new_bound_next_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_next_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorPrototypeNext(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorInternalNext(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSV8BreakIterator>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSV8BreakIterator::Next(isolate, break_iterator).internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorInternalNext(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorPrototypeCurrent(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.current".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSV8BreakIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSV8BreakIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_current = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_current(break_iterator.internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_current.internal_op_deref_const_1a7e3()) {
        return bound_current.internal_op_deref_const_1a7e3();
    }
    let new_bound_current_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSV8BreakIterator>(break_iterator),
        builtin::V8BreakIteratorInternalCurrent,
        0,
    );
    JSV8BreakIterator::set_bound_current(
        break_iterator.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Undefined_JSFunction::internal_new_T_674_418ab::<JSFunction>(
            new_bound_current_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_current_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeCurrent(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorPrototypeCurrent(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorInternalCurrent(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSV8BreakIterator>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSV8BreakIterator::Current(isolate, break_iterator).internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalCurrent(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorInternalCurrent(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorPrototypeBreakType(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.v8BreakIterator.prototype.breakType".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSV8BreakIterator(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let break_iterator = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSV8BreakIterator>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_break_type = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_break_type(break_iterator.internal_op_arrow_const_e867b().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_break_type.internal_op_deref_const_1a7e3()) {
        return bound_break_type.internal_op_deref_const_1a7e3();
    }
    let new_bound_break_type_function = CreateBoundFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSV8BreakIterator>(break_iterator),
        builtin::V8BreakIteratorInternalBreakType,
        0,
    );
    JSV8BreakIterator::set_bound_break_type(
        break_iterator.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Undefined_JSFunction::internal_new_T_674_418ab::<JSFunction>(
            new_bound_break_type_function.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_break_type_function.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorPrototypeBreakType(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorPrototypeBreakType(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_V8BreakIteratorInternalBreakType(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle::<JSV8BreakIterator>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSV8BreakIterator>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(JSV8BreakIterator::BreakType(isolate, break_iterator).base.base)
}

impl CppBuiltin {
    pub unsafe fn V8BreakIteratorInternalBreakType(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_V8BreakIteratorInternalBreakType(args, isolate).base.ptr()
    }
}
