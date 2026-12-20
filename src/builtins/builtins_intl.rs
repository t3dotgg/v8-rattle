// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-intl.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool, Maybe_f64};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::ctype::isalpha;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kAdapt, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSCollator,
    DirectHandle_JSDateTimeFormat, DirectHandle_JSDisplayNames, DirectHandle_JSDurationFormat, DirectHandle_JSFunction,
    DirectHandle_JSListFormat, DirectHandle_JSLocale, DirectHandle_JSNumberFormat, DirectHandle_JSObject,
    DirectHandle_JSPluralRules, DirectHandle_JSReceiver, DirectHandle_JSRelativeTimeFormat,
    DirectHandle_JSSegmentIterator, DirectHandle_JSSegmenter, DirectHandle_JSSegments, DirectHandle_JSV8BreakIterator,
    DirectHandle_Map, DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_SharedFunctionInfo,
    DirectHandle_String_, HandleScope, Handle_JSCollator, Handle_Object, direct_handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_4ad8, Cast_JSCollator_JSAny_Handle, Cast_JSCollator_Object_Tagged, Cast_JSDateTimeFormat_JSAny_Handle,
    Cast_JSDateTimeFormat_JSObject_Handle, Cast_JSDateTimeFormat_Object_Tagged, Cast_JSDisplayNames_JSAny_Handle,
    Cast_JSDurationFormat_JSAny_Handle, Cast_JSListFormat_JSAny_Handle, Cast_JSLocale_JSAny_Handle,
    Cast_JSLocale_Object_DirectHandle, Cast_JSNumberFormat_JSAny_Handle, Cast_JSNumberFormat_Object_Tagged,
    Cast_JSObject_JSAny_Handle, Cast_JSPluralRules_JSAny_Handle, Cast_JSReceiver_HeapObject_Handle,
    Cast_JSReceiver_JSAny_DirectHandle, Cast_JSReceiver_JSAny_Handle, Cast_JSSegmentIterator_JSAny_Handle,
    Cast_JSSegmenter_JSAny_Handle, Cast_JSSegments_JSAny_Handle, Cast_JSV8BreakIterator_JSAny_Handle,
    Cast_JSV8BreakIterator_Object_Tagged, Cast_SeqOneByteString_Object_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_object::{
    IsJSCollator, IsJSDateTimeFormat, IsJSDateTimeFormat_Tagged_HeapObject, IsJSDisplayNames, IsJSDurationFormat,
    IsJSListFormat, IsJSLocale, IsJSNumberFormat, IsJSObject, IsJSPluralRules, IsJSReceiver, IsJSRelativeTimeFormat,
    IsJSSegmentIterator, IsJSSegmenter, IsJSSegments, IsJSV8BreakIterator, IsSeqOneByteString, IsString,
};
use crate::src::objects::intl_objects::{
    IcuBreakIteratorWithText, Intl, intl_bound_function_context_slot, intl_compare_strings_options,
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
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::JSSegmentIterator;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::managed::{
    CppGCManaged_IcuBreakIteratorWithText, CppGCManaged_IcuBreakIteratorWithText_Ptr, Managed_Collator,
    Managed_Collator_Ptr,
};
use crate::src::objects::objects::{IsNaN, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::option_utils::CoerceOptionsToObject;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, String_};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_JSFunction_Undefined, Tagged_Union_Undefined_JSFunction};
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_StringPrototypeToUpperCaseIntl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if IsNullOrUndefined(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"String.prototype.toUpperCase".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut string = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args))
        .To_String__DirectHandle_String__ptr(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let mut result__ = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !Intl::ConvertToUpper(isolate, string).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToUpperCaseIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringPrototypeToUpperCaseIntl(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_StringPrototypeNormalizeIntl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kStringNormalize);
    if IsNullOrUndefined(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"String.prototype.normalize".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut string = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args))
        .To_String__DirectHandle_String__ptr(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let form_input = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut result__ = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !Intl::Normalize(isolate, string, form_input).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeNormalizeIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringPrototypeNormalizeIntl(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_StringPrototypeLocaleCompareIntl(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kStringLocaleCompare);
    if IsNullOrUndefined(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        *Builtin_Impl_StringPrototypeLocaleCompareIntl_kMethod.p(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut str1 = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args))
        .To_String__DirectHandle_String__ptr(&raw mut str1)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut str2 = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String__DirectHandle_String__ptr(&raw mut str2)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    let mut result = Intl::StringLocaleCompare(
        isolate,
        str1,
        str2,
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 3)),
        *Builtin_Impl_StringPrototypeLocaleCompareIntl_kMethod.p(),
    );
    if !result.base.base.base.base.base.__Cr_has_value_const_aec2f() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(*optional_i32::value(&raw mut result)).base)
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeLocaleCompareIntl(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.v8BreakIterator.supportedLocalesOf".as_ptr(),
        JSV8BreakIterator::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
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

pub unsafe fn Builtin_Impl_NumberFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.NumberFormat.supportedLocalesOf".as_ptr(),
        JSNumberFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.formatToParts".as_ptr();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSNumberFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let number_format =
        Cast_JSNumberFormat_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut x = Handle_Object::new();
    if args.length() >= 2 {
        x = BuiltinArguments::at_Object(&raw const args, 1);
    } else {
        x = Handle_Object::new_HeapNumber(FactoryBase_Factory::nan_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSNumberFormat::FormatToParts(isolate, DirectHandle_JSNumberFormat::new_JSNumberFormat(number_format), x)
        .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }

    pub unsafe fn DateTimeFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
                        method_name,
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
    let format_holder =
        Cast_JSReceiver_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut date_time_format = DirectHandle_JSDateTimeFormat::new();
    let isolate___2 = isolate;
    if !JSDateTimeFormat::UnwrapDateTimeFormat(isolate, format_holder).To_JSDateTimeFormat(&raw mut date_time_format) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_JSObject::new();
    let isolate___3 = isolate;
    if !JSDateTimeFormat::ResolvedOptions(isolate, date_time_format).To_JSObject(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DateTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateTimeFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.DateTimeFormat.supportedLocalesOf".as_ptr(),
        JSDateTimeFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DateTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let date_format_holder =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let factory = Isolate::factory(isolate);
    if !IsJSDateTimeFormat_Tagged_HeapObject(date_format_holder.op_deref().base) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSObject(
                    Isolate::factory(isolate___2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        factory as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    date_format_holder,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let dtf = Cast_JSDateTimeFormat_JSObject_Handle(date_format_holder, SourceLocation::CurrentIfDebug());
    let x = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___3 = isolate;
    if !JSDateTimeFormat::FormatToParts(
        isolate,
        DirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(dtf),
        x,
        false,
        method_name,
    )
    .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

// Common code for DateTimeFormatPrototypeFormatRange(|ToParts)
pub unsafe fn DateTimeFormatRange_JSArray_FormatRangeToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    if !IsJSDateTimeFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let dtf = Cast_JSDateTimeFormat_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let end_date = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    if IsUndefined(start_date.op_deref()) || IsUndefined(end_date.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___3 = isolate;
    if !JSDateTimeFormat::FormatRangeToParts(
        isolate,
        DirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(dtf),
        start_date,
        end_date,
        method_name,
    )
    .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn DateTimeFormatRange_String__FormatRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    if !IsJSDateTimeFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let dtf = Cast_JSDateTimeFormat_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    // 3. If startDate is undefined or endDate is undefined, throw a TypeError
    // exception.
    let start_date = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let end_date = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    if IsUndefined(start_date.op_deref()) || IsUndefined(end_date.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kInvalidTimeValue)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !JSDateTimeFormat::FormatRange(
        isolate,
        DirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(dtf),
        start_date,
        end_date,
        method_name,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DateTimeFormatPrototypeFormatRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    pub unsafe fn DateTimeFormatPrototypeFormatRangeToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
    object: DirectHandle_JSObject,
    builtin: Builtin,
    len: i32,
) -> DirectHandle_JSFunction {
    let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
        Context::native_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    let context = Factory::NewBuiltinContext(
        Isolate::factory(isolate),
        native_context,
        intl_bound_function_context_slot::kLength,
    );
    Context::SetNoCell(
        context.op_arrow().op_arrow().op_arrow(),
        intl_bound_function_context_slot::kBoundFunction,
        Tagged_Object::new_TaggedImpl_1_usize(object.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
        Isolate::factory(isolate),
        MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        builtin,
        len,
        kAdapt,
        function_kind::kNormalFunction,
    ));
    {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, info, context);
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(
            &raw mut t_1,
            DirectHandle_Map::new_Map(Isolate::function_without_prototype_map(isolate)),
        )))
    }
}

// *
// Common code shared between DateTimeFormatConstructor and
// NumberFormatConstructor
pub unsafe fn LegacyFormatConstructor_JSDateTimeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    constructor: DirectHandle_JSAny,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    let mut new_target = DirectHandle_JSReceiver::new();
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be NewTarget.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        new_target = DirectHandle_JSReceiver::new_JSFunction(BuiltinArguments::target(&raw const args));
    } else {
        new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
            BuiltinArguments::new_target(&raw const args),
            SourceLocation::CurrentIfDebug(),
        ));
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = DirectHandle_Map::new();
    let isolate__ = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = DirectHandle_JSDateTimeFormat::new();
    let isolate___2 = isolate;
    if !JSDateTimeFormat::New(isolate, map, locales, options, method_name).To_JSDateTimeFormat(&raw mut format) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 4. Let this be the this value.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let receiver = DirectHandle_JSAny::new_JSAny(BuiltinArguments::receiver(&raw const args));
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle_Object::new();
        let isolate___3 = isolate;
        if !Object::OrdinaryHasInstance(isolate, constructor, receiver)
            .To_Object_DirectHandle_Object_ptr(&raw mut ordinary_has_instance_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        if Object::BooleanValue_Isolate(ordinary_has_instance_obj.op_deref(), isolate) {
            if !IsJSReceiver(receiver.op_deref().base) {
                let isolate___4 = isolate;
                return Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String__aec3(
                            Isolate::factory(isolate___4),
                            message_template::kIncompatibleMethodReceiver,
                            FactoryBase_Factory::NewStringFromAsciiChecked(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                method_name,
                                allocation_type::kYoung,
                            ),
                            receiver,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            let rec = Cast_JSReceiver_JSAny_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut desc, DirectHandle_JSAny::new_JSDateTimeFormat(format));
            PropertyDescriptor::set_writable(&raw mut desc, false);
            PropertyDescriptor::set_enumerable(&raw mut desc, false);
            PropertyDescriptor::set_configurable(&raw mut desc, false);
            let success = JSReceiver::DefineOwnProperty(
                isolate,
                rec,
                DirectHandle_Object::new_Symbol(FactoryBase_Factory::intl_fallback_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                &raw mut desc,
                Just_ShouldThrow_148(kThrowOnError),
            );
            if success.IsEmpty() {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            rt::check!(Maybe_bool::FromJust_const(&raw const success), V8_Fatal, c"success.FromJust()");
            // b. b. Return this.
            return receiver.op_deref().base;
        }
    }
    // 6. Return format.
    Tagged_Object::new_TaggedImpl_1_usize(format.op_deref().base.base)
}

pub unsafe fn LegacyFormatConstructor_JSNumberFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    constructor: DirectHandle_JSAny,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    let mut new_target = DirectHandle_JSReceiver::new();
    // 1. If NewTarget is undefined, let newTarget be the active
    // function object, else let newTarget be NewTarget.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        new_target = DirectHandle_JSReceiver::new_JSFunction(BuiltinArguments::target(&raw const args));
    } else {
        new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
            BuiltinArguments::new_target(&raw const args),
            SourceLocation::CurrentIfDebug(),
        ));
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    // 2. Let format be ? OrdinaryCreateFromConstructor(newTarget,
    // "%<T>Prototype%", ...).
    let mut map = DirectHandle_Map::new();
    let isolate__ = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 3. Perform ? Initialize<T>(Format, locales, options).
    let mut format = DirectHandle_JSNumberFormat::new();
    let isolate___2 = isolate;
    if !JSNumberFormat::New(isolate, map, locales, options, method_name).To_JSNumberFormat(&raw mut format) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 4. Let this be the this value.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let receiver = DirectHandle_JSAny::new_JSAny(BuiltinArguments::receiver(&raw const args));
        // 5. If NewTarget is undefined and ? OrdinaryHasInstance(%<T>%, this)
        // is true, then Look up the intrinsic value that has been stored on
        // the context.
        let mut ordinary_has_instance_obj = DirectHandle_Object::new();
        let isolate___3 = isolate;
        if !Object::OrdinaryHasInstance(isolate, constructor, receiver)
            .To_Object_DirectHandle_Object_ptr(&raw mut ordinary_has_instance_obj)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        if Object::BooleanValue_Isolate(ordinary_has_instance_obj.op_deref(), isolate) {
            if !IsJSReceiver(receiver.op_deref().base) {
                let isolate___4 = isolate;
                return Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_String__aec3(
                            Isolate::factory(isolate___4),
                            message_template::kIncompatibleMethodReceiver,
                            FactoryBase_Factory::NewStringFromAsciiChecked(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                method_name,
                                allocation_type::kYoung,
                            ),
                            receiver,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            }
            let rec = Cast_JSReceiver_JSAny_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
            // a. Perform ? DefinePropertyOrThrow(this,
            // %Intl%.[[FallbackSymbol]], PropertyDescriptor{ [[Value]]: format,
            // [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: false }).
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(&raw mut desc, DirectHandle_JSAny::new_JSNumberFormat(format));
            PropertyDescriptor::set_writable(&raw mut desc, false);
            PropertyDescriptor::set_enumerable(&raw mut desc, false);
            PropertyDescriptor::set_configurable(&raw mut desc, false);
            let success = JSReceiver::DefineOwnProperty(
                isolate,
                rec,
                DirectHandle_Object::new_Symbol(FactoryBase_Factory::intl_fallback_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                &raw mut desc,
                Just_ShouldThrow_148(kThrowOnError),
            );
            if success.IsEmpty() {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            rt::check!(Maybe_bool::FromJust_const(&raw const success), V8_Fatal, c"success.FromJust()");
            // b. b. Return this.
            return receiver.op_deref().base;
        }
    }
    // 6. Return format.
    Tagged_Object::new_TaggedImpl_1_usize(format.op_deref().base.base)
}

// *
// Common code shared by ListFormat, RelativeTimeFormat, PluralRules, and
// Segmenter
pub unsafe fn DisallowCallConstructor_JSDisplayNames(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSDisplayNames::new();
    let isolate___3 = isolate;
    if !JSDisplayNames::New(isolate, map, locales, options, method_name).To_JSDisplayNames(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn DisallowCallConstructor_JSDurationFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSDurationFormat::new();
    let isolate___3 = isolate;
    if !JSDurationFormat::New(isolate, map, locales, options, method_name).To_JSDurationFormat(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn DisallowCallConstructor_JSListFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSListFormat::new();
    let isolate___3 = isolate;
    if !JSListFormat::New(isolate, map, locales, options, method_name).To_JSListFormat(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn DisallowCallConstructor_JSPluralRules(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSPluralRules::new();
    let isolate___3 = isolate;
    if !JSPluralRules::New(isolate, map, locales, options, method_name).To_JSPluralRules(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn DisallowCallConstructor_JSRelativeTimeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSRelativeTimeFormat::new();
    let isolate___3 = isolate;
    if !JSRelativeTimeFormat::New(isolate, map, locales, options, method_name)
        .To_JSRelativeTimeFormat(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn DisallowCallConstructor_JSSegmenter(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    feature: Isolate_UseCounterFeature,
    method_name: *const i8,
) -> Tagged_Object {
    Isolate::CountUsage(isolate, feature);
    // 1. If NewTarget is undefined, throw a TypeError exception.
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSSegmenter::new();
    let isolate___3 = isolate;
    if !JSSegmenter::New(isolate, map, locales, options, method_name).To_JSSegmenter(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

// *
// Common code shared by Collator and V8BreakIterator
pub unsafe fn CallOrConstructConstructor_JSCollator(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    let mut new_target = DirectHandle_JSReceiver::new();
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        new_target = DirectHandle_JSReceiver::new_JSFunction(BuiltinArguments::target(&raw const args));
    } else {
        new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
            BuiltinArguments::new_target(&raw const args),
            SourceLocation::CurrentIfDebug(),
        ));
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut map = DirectHandle_Map::new();
    let isolate__ = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = Handle_JSCollator::new();
    let isolate___2 = isolate;
    if !JSCollator::New(isolate, map, locales, options, method_name).To_JSCollator(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn CallOrConstructConstructor_JSV8BreakIterator(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    let mut new_target = DirectHandle_JSReceiver::new();
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        new_target = DirectHandle_JSReceiver::new_JSFunction(BuiltinArguments::target(&raw const args));
    } else {
        new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
            BuiltinArguments::new_target(&raw const args),
            SourceLocation::CurrentIfDebug(),
        ));
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut map = DirectHandle_Map::new();
    let isolate__ = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_JSV8BreakIterator::new();
    let isolate___2 = isolate;
    if !JSV8BreakIterator::New(isolate, map, locales, options, method_name).To_JSV8BreakIterator(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DisplayNamesConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
    pub unsafe fn DisplayNamesPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisplayNamesPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDisplayNames(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.DisplayNames.prototype.resolvedOptions".as_ptr(),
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
    let holder =
        Cast_JSDisplayNames_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSDisplayNames::ResolvedOptions(isolate, DirectHandle_JSDisplayNames::new_JSDisplayNames(holder))
            .op_deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn DisplayNamesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisplayNamesSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.DisplayNames.supportedLocalesOf".as_ptr(),
        JSDisplayNames::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DisplayNamesPrototypeOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DisplayNamesPrototypeOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DisplayNamesPrototypeOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDisplayNames(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.DisplayNames.prototype.of".as_ptr(),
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
    let holder =
        Cast_JSDisplayNames_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let code_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !JSDisplayNames::Of(isolate, DirectHandle_JSDisplayNames::new_JSDisplayNames(holder), code_obj)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn DurationFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
    pub unsafe fn DurationFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DurationFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDurationFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.DurationFormat.prototype.resolvedOptions".as_ptr(),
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
    let holder = Cast_JSDurationFormat_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSDurationFormat::ResolvedOptions(isolate, DirectHandle_JSDurationFormat::new_JSDurationFormat(holder))
            .op_deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn DurationFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DurationFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.DurationFormat.supportedLocalesOf".as_ptr(),
        JSDurationFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DurationFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DurationFormatPrototypeFormat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatPrototypeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDurationFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.DurationFormat.prototype.format".as_ptr(),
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
    let holder = Cast_JSDurationFormat_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !JSDurationFormat::Format(
        isolate,
        DirectHandle_JSDurationFormat::new_JSDurationFormat(holder),
        DirectHandle_Object::new_Object(value),
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DurationFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DurationFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DurationFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDurationFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.DurationFormat.prototype.formatToParts".as_ptr(),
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
    let holder = Cast_JSDurationFormat_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSDurationFormat::FormatToParts(
        isolate,
        DirectHandle_JSDurationFormat::new_JSDurationFormat(holder),
        DirectHandle_Object::new_Object(value),
    )
    .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Builtin_Impl_NumberFormatConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    LegacyFormatConstructor_JSNumberFormat(
        args,
        isolate,
        crate::include::v8_isolate::Isolate::kNumberFormat,
        DirectHandle_JSAny::new_JSFunction(Isolate::intl_number_format_function(isolate)),
        c"Intl.NumberFormat".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn NumberFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"Intl.NumberFormat.prototype.resolvedOptions".as_ptr();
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
                        method_name,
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
    let number_format_holder =
        Cast_JSReceiver_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. Let nf be ? UnwrapNumberFormat(nf)
    let mut number_format = DirectHandle_JSNumberFormat::new();
    let isolate___2 = isolate;
    if !JSNumberFormat::UnwrapNumberFormat(isolate, DirectHandle_JSReceiver::new_JSReceiver(number_format_holder))
        .To_JSNumberFormat(&raw mut number_format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(JSNumberFormat::ResolvedOptions(isolate, number_format).op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberFormatPrototypeFormatNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.NumberFormat.prototype.format".as_ptr();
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
                        method_name,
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
    let receiver =
        Cast_JSReceiver_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. Let nf be ? UnwrapNumberFormat(nf).
    let mut number_format = DirectHandle_JSNumberFormat::new();
    let isolate___2 = isolate;
    if !JSNumberFormat::UnwrapNumberFormat(isolate, DirectHandle_JSReceiver::new_JSReceiver(receiver))
        .To_JSNumberFormat(&raw mut number_format)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let bound_format = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSNumberFormat::bound_format(number_format.op_arrow().op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    // 4. If nf.[[BoundFormat]] is undefined, then
    if !IsUndefined(bound_format.op_deref()) {
        // 5. Return nf.[[BoundFormat]].
        return bound_format.op_deref();
    }
    let new_bound_format_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSNumberFormat(number_format),
        builtin::NumberFormatInternalFormatNumber,
        1,
    );
    // 4. c. Set nf.[[BoundFormat]] to F.
    JSNumberFormat::set_bound_format(
        number_format.op_arrow().op_arrow().op_arrow(),
        Tagged_Union_JSFunction_Undefined::new_JSFunction(new_bound_format_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    // 5. Return nf.[[BoundFormat]].
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_format_function.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatPrototypeFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatNumber(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberFormatInternalFormatNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    // 1. Let nf be F.[[NumberFormat]].
    // 2. Assert: Type(nf) is Object and nf has an
    //    [[InitializedNumberFormat]] internal slot.
    let number_format = DirectHandle_JSNumberFormat::new_Tagged_JSNumberFormat(
        Cast_JSNumberFormat_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // 3. If value is not provided, let value be undefined.
    let value = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !JSNumberFormat::NumberFormatFunction(isolate, number_format, value).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberFormatInternalFormatNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatInternalFormatNumber(args, isolate).base.ptr()
    }
}

// Common code for NumberFormatPrototypeFormatRange(|ToParts)
pub unsafe fn NumberFormatRange_JSArray_415b(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    if !IsJSNumberFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let nf =
        Cast_JSNumberFormat_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let start = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let end = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if IsUndefined(start.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars_6(
                        factory,
                        c"start".as_ptr() as *const [i8; 6],
                        allocation_type::kYoung,
                    ),
                    start,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsUndefined(end.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate___3),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars_4(
                        factory,
                        c"end".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    end,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___4 = isolate;
    if !JSNumberFormat::FormatNumericRangeToParts(
        isolate,
        DirectHandle_JSNumberFormat::new_JSNumberFormat(nf),
        start,
        end,
    )
    .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn NumberFormatRange_String__FormatNumericRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> Tagged_Object {
    if !IsJSNumberFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let nf =
        Cast_JSNumberFormat_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let start = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let end = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let factory = Isolate::factory(isolate);
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    if IsUndefined(start.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars_6(
                        factory,
                        c"start".as_ptr() as *const [i8; 6],
                        allocation_type::kYoung,
                    ),
                    start,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsUndefined(end.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate___3),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars_4(
                        factory,
                        c"end".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    end,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___4 = isolate;
    if !JSNumberFormat::FormatNumericRange(isolate, DirectHandle_JSNumberFormat::new_JSNumberFormat(nf), start, end)
        .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatRange(args, isolate).base.ptr()
    }
}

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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberFormatPrototypeFormatRangeToParts(args, isolate).base.ptr()
    }

    pub unsafe fn DateTimeFormatConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
        DirectHandle_JSAny::new_JSFunction(Isolate::intl_date_time_format_function(isolate)),
        c"Intl.DateTimeFormat".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn DateTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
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
                        method_name,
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
    let receiver =
        Cast_JSReceiver_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. Let dtf be ? UnwrapDateTimeFormat(dtf).
    let mut format = DirectHandle_JSDateTimeFormat::new();
    let isolate___2 = isolate;
    if !JSDateTimeFormat::UnwrapDateTimeFormat(isolate, receiver).To_JSDateTimeFormat(&raw mut format) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let bound_format = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSDateTimeFormat::bound_format(format.op_arrow().op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    // 4. If dtf.[[BoundFormat]] is undefined, then
    if !IsUndefined(bound_format.op_deref()) {
        // 5. Return dtf.[[BoundFormat]].
        return bound_format.op_deref();
    }
    let new_bound_format_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSDateTimeFormat(format),
        builtin::DateTimeFormatInternalFormat,
        1,
    );
    // 4.c. Set dtf.[[BoundFormat]] to F.
    JSDateTimeFormat::set_bound_format(
        format.op_arrow().op_arrow().op_arrow(),
        Tagged_Union_JSFunction_Undefined::new_JSFunction(new_bound_format_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    // 5. Return dtf.[[BoundFormat]].
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_format_function.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DateTimeFormatInternalFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateTimeFormatInternalFormat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateTimeFormatInternalFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    // 1. Let dtf be F.[[DateTimeFormat]].
    // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
    // internal slot.
    let date_format_holder = DirectHandle_JSDateTimeFormat::new_Tagged_JSDateTimeFormat(
        Cast_JSDateTimeFormat_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let date = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !JSDateTimeFormat::DateTimeFormat(isolate, date_format_holder, date, c"DateTime Format Functions".as_ptr())
        .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Builtin_Impl_IntlGetCanonicalLocales(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut result__ = DirectHandle_JSArray::new();
    let isolate__ = isolate;
    if !Intl::GetCanonicalLocales(isolate, locales).To_JSArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn IntlGetCanonicalLocales(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_IntlGetCanonicalLocales(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_IntlSupportedValuesOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut result__ = DirectHandle_JSArray::new();
    let isolate__ = isolate;
    if !Intl::SupportedValuesOf(isolate, locales).To_JSArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn IntlSupportedValuesOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_IntlSupportedValuesOf(args, isolate).base.ptr()
    }
}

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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ListFormatConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ListFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSListFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.ListFormat.prototype.resolvedOptions".as_ptr(),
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
    let format_holder =
        Cast_JSListFormat_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSListFormat::ResolvedOptions(isolate, DirectHandle_JSListFormat::new_JSListFormat(format_holder))
            .op_deref()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ListFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ListFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.ListFormat.supportedLocalesOf".as_ptr(),
        JSListFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn ListFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ListFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocaleConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocale);
    let method_name: *const i8 = c"Intl.Locale".as_ptr();
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kConstructorNotFunction,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Construct]]
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let tag = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut map = DirectHandle_Map::new();
    let isolate___2 = isolate;
    if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map_DirectHandle_Map_ptr(&raw mut map) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 7. If Type(tag) is not String or Object, throw a TypeError exception.
    if !IsString(tag.op_deref()) && !IsJSReceiver(tag.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kLocaleNotEmpty)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut locale_string = DirectHandle_String_::new();
    // 8. If Type(tag) is Object and tag has an [[InitializedLocale]] internal
    // slot, then
    if IsJSLocale(tag.op_deref()) {
        // a. Let tag be tag.[[Locale]].
        locale_string = JSLocale::ToString_Isolate_ptr(
            isolate,
            Cast_JSLocale_Object_DirectHandle(tag, SourceLocation::CurrentIfDebug()),
        );
    } else {
        let isolate___4 = isolate;
        if !Object::ToString_Object_DirectHandle(isolate, tag).To_String_(&raw mut locale_string) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
    }
    // 10. Set options to ? CoerceOptionsToObject(options).
    let mut options_object = DirectHandle_JSReceiver::new();
    let isolate___5 = isolate;
    if !CoerceOptionsToObject(isolate, options, method_name).To_JSReceiver(&raw mut options_object) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_JSLocale::new();
    let isolate___6 = isolate;
    if !JSLocale::New(isolate, map, locale_string, options_object).To_JSLocale(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocaleConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocaleConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeMaximize(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.maximize".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSLocale::new();
    let isolate___2 = isolate;
    if !JSLocale::Maximize(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSLocale(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMaximize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeMaximize(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeMinimize(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.minimize".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSLocale::new();
    let isolate___2 = isolate;
    if !JSLocale::Minimize(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSLocale(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeMinimize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeMinimize(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetCalendars(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getCalendars".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSLocale::GetCalendars(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCalendars(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetCalendars(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetCollations(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getCollations".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSLocale::GetCollations(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetCollations(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetCollations(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetHourCycles(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getHourCycles".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSLocale::GetHourCycles(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetHourCycles(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetHourCycles(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetNumberingSystems(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getNumberingSystems".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSLocale::GetNumberingSystems(isolate, DirectHandle_JSLocale::new_JSLocale(locale))
        .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetNumberingSystems(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetNumberingSystems(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetTextInfo(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getTextInfo".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSObject::new();
    let isolate___2 = isolate;
    if !JSLocale::GetTextInfo(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSObject(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTextInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetTextInfo(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetTimeZones(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getTimeZones".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !JSLocale::GetTimeZones(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetTimeZones(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetTimeZones(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeGetWeekInfo(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLocaleInfoFunctions);
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.getWeekInfo".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_JSObject::new();
    let isolate___2 = isolate;
    if !JSLocale::GetWeekInfo(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).To_JSObject(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeGetWeekInfo(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeGetWeekInfo(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RelativeTimeFormatSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.RelativeTimeFormat.supportedLocalesOf".as_ptr(),
        JSRelativeTimeFormat::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RelativeTimeFormatPrototypeFormat(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSRelativeTimeFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.RelativeTimeFormat.prototype.format".as_ptr(),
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
    let format_holder = Cast_4ad8(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let value_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let unit_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !JSRelativeTimeFormat::Format(
        isolate,
        value_obj,
        unit_obj,
        DirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(format_holder),
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormat(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatPrototypeFormat(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RelativeTimeFormatPrototypeFormatToParts(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSRelativeTimeFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.RelativeTimeFormat.prototype.formatToParts".as_ptr(),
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
    let format_holder = Cast_4ad8(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let value_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let unit_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 2);
    let mut result__ = DirectHandle_JSArray::new();
    let isolate___2 = isolate;
    if !JSRelativeTimeFormat::FormatToParts(
        isolate,
        value_obj,
        unit_obj,
        DirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(format_holder),
    )
    .To_JSArray(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn RelativeTimeFormatPrototypeFormatToParts(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatPrototypeFormatToParts(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeLanguage(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.language".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Language(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeLanguage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeLanguage(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeScript(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.script".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Script(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeScript(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeScript(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeRegion(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.region".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Region(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeRegion(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeRegion(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeVariants(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.variants".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Variants(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeVariants(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeVariants(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeBaseName(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.baseName".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSLocale::BaseName(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeBaseName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeBaseName(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeCalendar(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.calendar".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Calendar(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCalendar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeCalendar(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeCaseFirst(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.caseFirst".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::CaseFirst(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCaseFirst(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeCaseFirst(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeCollation(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.collation".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Collation(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeCollation(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeCollation(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeFirstDayOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.firstDayOfWeek".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::FirstDayOfWeek(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeFirstDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeFirstDayOfWeek(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeHourCycle(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.hourCycle".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::HourCycle(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeHourCycle(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeHourCycle(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeNumeric(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.numeric".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::Numeric(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeNumeric(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeNumberingSystem(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.numberingSystem".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    JSLocale::NumberingSystem(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeNumberingSystem(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeNumberingSystem(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_LocalePrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSLocale(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Locale.prototype.toString".as_ptr(),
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
    let locale =
        Cast_JSLocale_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSLocale::ToString_Isolate_ptr(isolate, DirectHandle_JSLocale::new_JSLocale(locale)).op_deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn LocalePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_LocalePrototypeToString(args, isolate).base.ptr()
    }
}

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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_RelativeTimeFormatPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSRelativeTimeFormat(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.RelativeTimeFormat.prototype.resolvedOptions".as_ptr(),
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
    let format_holder = Cast_4ad8(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSRelativeTimeFormat::ResolvedOptions(
            isolate,
            DirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(format_holder),
        )
        .op_deref()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_RelativeTimeFormatPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn IsFastLocale(maybe_locale: Tagged_Object) -> bool {
    let no_gc = DisallowGarbageCollection::new();
    if !IsSeqOneByteString(maybe_locale) {
        return false;
    }
    let locale = Cast_SeqOneByteString_Object_Tagged(maybe_locale, SourceLocation::CurrentIfDebug());
    let chars = SeqOneByteString::GetChars(locale.op_arrow(), no_gc);
    if String_::length(&raw const (*locale.op_arrow()).base.base) < 2
        || isalpha(*chars.add(0) as i32) == 0
        || isalpha(*chars.add(1) as i32) == 0
    {
        return false;
    }
    if String_::length(&raw const (*locale.op_arrow()).base.base) != 2
        && (String_::length(&raw const (*locale.op_arrow()).base.base) != 5
            || *chars.add(2) != b'-'
            || isalpha(*chars.add(3) as i32) == 0
            || isalpha(*chars.add(4) as i32) == 0)
    {
        return false;
    }
    let first = (*chars.add(0) | 0x20) as i8;
    let second = (*chars.add(1) | 0x20) as i8;
    let mut language: [i8; 2] = [first, second];
    !Intl::LocaleRequiresSpecialCaseMapping(string_view::new_i8_ptr_usize(
        &raw mut language as *const i8,
        size_of::<[i8; 2]>(),
    ))
}

pub unsafe fn Builtin_Impl_StringPrototypeToLocaleUpperCase(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_locale = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    if IsNullOrUndefined(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCalledOnNullOrUndefined,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"String.prototype.toLocaleUpperCase".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut string = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Object::ToString_JSAny_Handle(isolate, BuiltinArguments::receiver(&raw const args))
        .To_String__DirectHandle_String__ptr(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let can_use_fast_path: bool = if IsUndefined(maybe_locale.op_deref()) {
        !Isolate::DefaultLocaleMayRequireSpecialCaseMapping(isolate)
    } else {
        IsFastLocale(maybe_locale.op_deref())
    };
    if can_use_fast_path {
        string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        let mut result__ = DirectHandle_String_::new();
        let isolate___3 = isolate;
        if !Intl::ConvertToUpper(isolate, string).To_String_(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
    } else {
        let mut result___2 = DirectHandle_String_::new();
        let isolate___4 = isolate;
        if !Intl::StringLocaleConvertCase(isolate, string, true, maybe_locale).To_String_(&raw mut result___2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result___2.op_deref().base.base)
    }
}

impl CppBuiltin {
    pub unsafe fn StringPrototypeToLocaleUpperCase(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StringPrototypeToLocaleUpperCase(args, isolate).base.ptr()
    }
}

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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_PluralRulesPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSPluralRules(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.PluralRules.prototype.resolvedOptions".as_ptr(),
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
    let plural_rules_holder =
        Cast_JSPluralRules_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSPluralRules::ResolvedOptions(isolate, DirectHandle_JSPluralRules::new_JSPluralRules(plural_rules_holder))
            .op_deref()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_PluralRulesPrototypeSelect(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSPluralRules(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.PluralRules.prototype.select".as_ptr(),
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
    let plural_rules =
        Cast_JSPluralRules_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. Let n be ? ToNumber(value).
    let mut number = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, number).To_Object(&raw mut number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let number_double = Object::NumberValue_Tagged_Object(number.op_deref());
    let mut result__ = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !JSPluralRules::ResolvePlural(
        isolate,
        DirectHandle_JSPluralRules::new_JSPluralRules(plural_rules),
        number_double,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelect(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesPrototypeSelect(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_PluralRulesPrototypeSelectRange(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSPluralRules(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.PluralRules.prototype.selectRange".as_ptr(),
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
    let plural_rules =
        Cast_JSPluralRules_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 3. If start is undefined or end is undefined, throw a TypeError exception.
    let start = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let end = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    if IsUndefined(start.op_deref()) {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_6122(
                    Isolate::factory(isolate___2),
                    message_template::kInvalid,
                    FactoryBase_Factory::startRange_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    start,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsUndefined(end.op_deref()) {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_6122(
                    Isolate::factory(isolate___3),
                    message_template::kInvalid,
                    FactoryBase_Factory::endRange_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    end,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 4. Let x be ? ToNumber(start).
    let mut x = DirectHandle_Object::new();
    let isolate___4 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, start).To_Object(&raw mut x) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    // 5. Let y be ? ToNumber(end).
    let mut y = DirectHandle_Object::new();
    let isolate___5 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, end).To_Object(&raw mut y) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    // 6. Return ! ResolvePluralRange(pr, x, y).
    if IsNaN(x.op_deref()) {
        let isolate___6 = isolate;
        return Isolate::Throw(
            isolate___6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_3487(
                    Isolate::factory(isolate___6),
                    message_template::kInvalid,
                    FactoryBase_Factory::startRange_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    x,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if IsNaN(y.op_deref()) {
        let isolate___7 = isolate;
        return Isolate::Throw(
            isolate___7,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_3487(
                    Isolate::factory(isolate___7),
                    message_template::kInvalid,
                    FactoryBase_Factory::endRange_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    y,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___8 = isolate;
    if !JSPluralRules::ResolvePluralRange(
        isolate,
        DirectHandle_JSPluralRules::new_JSPluralRules(plural_rules),
        Object::NumberValue_Tagged_Object(x.op_deref()),
        Object::NumberValue_Tagged_Object(y.op_deref()),
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn PluralRulesPrototypeSelectRange(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesPrototypeSelectRange(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_PluralRulesSupportedLocalesOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.PluralRules.supportedLocalesOf".as_ptr(),
        JSPluralRules::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn PluralRulesSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_PluralRulesSupportedLocalesOf(args, isolate).base.ptr()
    }

    pub unsafe fn CollatorConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
    pub unsafe fn CollatorPrototypeResolvedOptions(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSCollator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Collator.prototype.resolvedOptions".as_ptr(),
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
    let collator_holder =
        Cast_JSCollator_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSCollator::ResolvedOptions(isolate, DirectHandle_JSCollator::new_JSCollator(collator_holder))
            .op_deref()
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CollatorSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorSupportedLocalesOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.Collator.supportedLocalesOf".as_ptr(),
        JSCollator::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn CollatorPrototypeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorPrototypeCompare(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorPrototypeCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let method_name: *const i8 = c"get Intl.Collator.prototype.compare".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSCollator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let collator =
        Cast_JSCollator_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 4. If collator.[[BoundCompare]] is undefined, then
    let bound_compare = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(JSCollator::bound_compare(collator.op_arrow().op_arrow()).base.base),
        isolate,
    );
    if !IsUndefined(bound_compare.op_deref()) {
        // 5. Return collator.[[BoundCompare]].
        return bound_compare.op_deref();
    }
    let new_bound_compare_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSCollator(collator),
        builtin::CollatorInternalCompare,
        2,
    );
    // 4.c. Set collator.[[BoundCompare]] to F.
    JSCollator::set_bound_compare(
        collator.op_arrow().op_arrow(),
        Tagged_Union_Undefined_JSFunction::new_JSFunction(new_bound_compare_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    // 5. Return collator.[[BoundCompare]].
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_compare_function.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn CollatorInternalCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CollatorInternalCompare(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CollatorInternalCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    // 1. Let collator be F.[[Collator]].
    // 2. Assert: Type(collator) is Object and collator has an
    // [[InitializedCollator]] internal slot.
    let collator = DirectHandle_JSCollator::new_Tagged_JSCollator(
        Cast_JSCollator_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // 3. If x is not provided, let x be undefined.
    let x = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    // 4. If y is not provided, let y be undefined.
    let y = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    // 5. Let X be ? ToString(x).
    let mut string_x = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, x).To_String_(&raw mut string_x) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // 6. Let Y be ? ToString(y).
    let mut string_y = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, y).To_String_(&raw mut string_y) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 7. Return CompareStrings(collator, X, Y).
    let mut icu_collator =
        Managed_Collator::ptr(JSCollator::icu_collator(collator.op_arrow().op_arrow().op_arrow()).op_arrow());
    let _icu_collator = rt::guard(&raw mut icu_collator);
    rt::check!(
        !Managed_Collator_Ptr::op_eq(&raw const icu_collator, std::ptr::null_mut::<rt::c_void>()),
        V8_Fatal,
        c"(icu_collator) != nullptr"
    );
    let result = Intl::CompareStrings(
        isolate,
        Managed_Collator_Ptr::op_deref(&raw mut icu_collator),
        string_x,
        string_y,
        intl_compare_strings_options::kNone,
    );
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result).base)
}

pub unsafe fn Builtin_Impl_SegmentIteratorPrototypeNext(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let method_name: *const i8 = c"%SegmentIterator.prototype%.next".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegmentIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let segment_iterator = Cast_JSSegmentIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result__ = DirectHandle_JSReceiver::new();
    let isolate___2 = isolate;
    if !JSSegmentIterator::Next(isolate, DirectHandle_JSSegmentIterator::new_JSSegmentIterator(segment_iterator))
        .To_JSReceiver(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmentIteratorPrototypeNext(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmentIteratorPrototypeNext(args, isolate).base.ptr()
    }
}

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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SegmenterSupportedLocalesOf(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let locales = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let options = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2));
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !Intl::SupportedLocalesOf(
        isolate,
        c"Intl.Segmenter.supportedLocalesOf".as_ptr(),
        JSSegmenter::GetAvailableLocales(),
        locales,
        options,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmenterSupportedLocalesOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterSupportedLocalesOf(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SegmenterPrototypeResolvedOptions(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegmenter(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Segmenter.prototype.resolvedOptions".as_ptr(),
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
    let segmenter =
        Cast_JSSegmenter_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        JSSegmenter::ResolvedOptions(isolate, DirectHandle_JSSegmenter::new_JSSegmenter(segmenter))
            .op_deref()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterPrototypeResolvedOptions(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SegmenterPrototypeSegment(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegmenter(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.Segmenter.prototype.segment".as_ptr(),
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
    let segmenter =
        Cast_JSSegmenter_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let input_text = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    // 3. Let string be ? ToString(string).
    let mut string = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Object::ToString_Object_Handle(isolate, input_text).To_String__DirectHandle_String__ptr(&raw mut string) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_JSSegments::new();
    let isolate___3 = isolate;
    if !JSSegments::Create(isolate, DirectHandle_JSSegmenter::new_JSSegmenter(segmenter), string)
        .To_JSSegments(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmenterPrototypeSegment(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmenterPrototypeSegment(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SegmentsPrototypeContaining(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let method_name: *const i8 = c"%Segments.prototype%.containing".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegments(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let segments =
        Cast_JSSegments_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let index = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    // 6. Let n be ? ToInteger(index).
    let mut n = 0.0f64;
    let isolate___2 = isolate;
    if !Maybe_f64::To(&Object::IntegerValue_Object_DirectHandle(isolate, index), &raw mut n) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_Object::new();
    let isolate___3 = isolate;
    if !JSSegments::Containing(isolate, DirectHandle_JSSegments::new_JSSegments(segments), n)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    result__.op_deref()
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeContaining(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SegmentsPrototypeContaining(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SegmentsPrototypeIterator(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let method_name: *const i8 = c"%SegmentIsPrototype%[@@iterator]".as_ptr();
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSSegments(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let segments =
        Cast_JSSegments_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut iterator_with_text = CppGCManaged_IcuBreakIteratorWithText::ptr(
        JSSegments::icu_iterator_with_text(segments.op_arrow().op_arrow()).op_arrow(),
    );
    let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
    let mut result__ = DirectHandle_JSSegmentIterator::new();
    let isolate___2 = isolate;
    if !JSSegmentIterator::Create(
        isolate,
        direct_handle_String_(JSSegments::raw_string(segments.op_arrow().op_arrow()), isolate),
        IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(
            &raw mut iterator_with_text,
        )),
        JSSegments::granularity(segments.op_arrow().op_arrow()),
    )
    .To_JSSegmentIterator(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn SegmentsPrototypeIterator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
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
    if !IsJSV8BreakIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Intl.v8BreakIterator.prototype.resolvedOptions".as_ptr(),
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
    let break_iterator = Cast_JSV8BreakIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        JSV8BreakIterator::ResolvedOptions(
            isolate,
            DirectHandle_JSV8BreakIterator::new_JSV8BreakIterator(break_iterator),
        )
        .op_deref()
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
    if !IsJSV8BreakIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let break_iterator = Cast_JSV8BreakIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_adopt_text = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_adopt_text(break_iterator.op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_adopt_text.op_deref()) {
        return bound_adopt_text.op_deref();
    }
    let new_bound_adopt_text_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSV8BreakIterator(break_iterator),
        builtin::V8BreakIteratorInternalAdoptText,
        1,
    );
    JSV8BreakIterator::set_bound_adopt_text(
        break_iterator.op_arrow().op_arrow(),
        Tagged_Union_Undefined_JSFunction::new_JSFunction(new_bound_adopt_text_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_adopt_text_function.op_deref().base.base)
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
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle_JSV8BreakIterator::new_Tagged_JSV8BreakIterator(
        Cast_JSV8BreakIterator_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let input_text = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut text = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, input_text).To_String__DirectHandle_String__ptr(&raw mut text) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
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
    if !IsJSV8BreakIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let break_iterator = Cast_JSV8BreakIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_first = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_first(break_iterator.op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_first.op_deref()) {
        return bound_first.op_deref();
    }
    let new_bound_first_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSV8BreakIterator(break_iterator),
        builtin::V8BreakIteratorInternalFirst,
        0,
    );
    JSV8BreakIterator::set_bound_first(
        break_iterator.op_arrow().op_arrow(),
        Tagged_Union_Undefined_JSFunction::new_JSFunction(new_bound_first_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_first_function.op_deref().base.base)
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
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle_JSV8BreakIterator::new_Tagged_JSV8BreakIterator(
        Cast_JSV8BreakIterator_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSV8BreakIterator::First(isolate, break_iterator).op_deref()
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
    if !IsJSV8BreakIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let break_iterator = Cast_JSV8BreakIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_next = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_next(break_iterator.op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_next.op_deref()) {
        return bound_next.op_deref();
    }
    let new_bound_next_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSV8BreakIterator(break_iterator),
        builtin::V8BreakIteratorInternalNext,
        0,
    );
    JSV8BreakIterator::set_bound_next(
        break_iterator.op_arrow().op_arrow(),
        Tagged_Union_Undefined_JSFunction::new_JSFunction(new_bound_next_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_next_function.op_deref().base.base)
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
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle_JSV8BreakIterator::new_Tagged_JSV8BreakIterator(
        Cast_JSV8BreakIterator_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSV8BreakIterator::Next(isolate, break_iterator).op_deref()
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
    if !IsJSV8BreakIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let break_iterator = Cast_JSV8BreakIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_current = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_current(break_iterator.op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_current.op_deref()) {
        return bound_current.op_deref();
    }
    let new_bound_current_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSV8BreakIterator(break_iterator),
        builtin::V8BreakIteratorInternalCurrent,
        0,
    );
    JSV8BreakIterator::set_bound_current(
        break_iterator.op_arrow().op_arrow(),
        Tagged_Union_Undefined_JSFunction::new_JSFunction(new_bound_current_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_current_function.op_deref().base.base)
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
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle_JSV8BreakIterator::new_Tagged_JSV8BreakIterator(
        Cast_JSV8BreakIterator_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
                intl_bound_function_context_slot::kBoundFunction,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSV8BreakIterator::Current(isolate, break_iterator).op_deref()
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
    if !IsJSV8BreakIterator(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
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
    let break_iterator = Cast_JSV8BreakIterator_JSAny_Handle(
        BuiltinArguments::receiver(&raw const args),
        SourceLocation::CurrentIfDebug(),
    );
    let bound_break_type = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            JSV8BreakIterator::bound_break_type(break_iterator.op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    if !IsUndefined(bound_break_type.op_deref()) {
        return bound_break_type.op_deref();
    }
    let new_bound_break_type_function = CreateBoundFunction(
        isolate,
        DirectHandle_JSObject::new_JSV8BreakIterator(break_iterator),
        builtin::V8BreakIteratorInternalBreakType,
        0,
    );
    JSV8BreakIterator::set_bound_break_type(
        break_iterator.op_arrow().op_arrow(),
        Tagged_Union_Undefined_JSFunction::new_JSFunction(new_bound_break_type_function.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(new_bound_break_type_function.op_deref().base.base)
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
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let break_iterator = DirectHandle_JSV8BreakIterator::new_Tagged_JSV8BreakIterator(
        Cast_JSV8BreakIterator_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().op_arrow().op_arrow(),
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
