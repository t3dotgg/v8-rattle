// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-list-format-inl.h, src/objects/js-list-format.cc, src/objects/js-list-format.h

use crate::imports::{
    constrainCategory, createInstance_UListFormatterType, formatStringsToValue, icu_78_ctor_Locale_ref_4c688,
    icu_78_ctor_c9fb0,
};
use crate::include::v8_maybe::{
    Just_vector_UnicodeString, Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_vector_UnicodeString,
    Maybe_vector_string, kNullMaybe, v8_Maybe_Style_93f63, v8_Maybe_Type_a4402,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{op_eq_ListFormatter, shared_ptr_ListFormatter};
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValue_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::FormattedList;
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_LIST;
use crate::lib::third_party::icu::source::i18n::unicode::ulistformatter::{
    ULISTFMT_TYPE_AND, ULISTFMT_TYPE_OR, ULISTFMT_TYPE_UNITS, ULISTFMT_WIDTH_NARROW, ULISTFMT_WIDTH_SHORT,
    ULISTFMT_WIDTH_WIDE, UListFormatterType, UListFormatterWidth,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::LazyInstanceImpl_82f4;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_8e027, __Cr_function_fn_f0760};
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Style_4e55c, __Cr_optional_Type_513de};
use crate::src::copies::lib::__vector::vector::vector_UnicodeString;
use crate::src::copies::lib::array::{__Cr_array_Style_3_afd1e, array_Type_3, to_array_const_string_view_3};
use crate::src::copies::lib::span::{__Cr_span_const_Style_b75b0, __Cr_span_const_Type_3553e, span_const_string_view};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSListFormat,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_String_, Handle_Object, Handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSListFormat, MaybeDirectHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_61535;
use crate::src::objects::casting::{Cast_3f94, Cast_JSListFormat_JSObject_Handle, Cast_String__Object_Handle};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::intl_objects::{Intl, Intl_AvailableLocales_CheckListPattern, Intl_ResolvedLocale};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::{Managed_ListFormatter, Managed_ListFormatter_Ptr};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{
    GetOptionsObject, internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_8cc2c,
    internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_336e5,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_Foreign, Tagged_JSObject, Tagged_Managed_ListFormatter, Tagged_Object, Tagged_String_,
};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_String_, internal_SmiBitFieldMember_Flags_f9c6d,
};

impl JSListFormat {
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_formatter(this: *const Self) -> Tagged_Managed_ListFormatter {
        Cast_3f94((*this).icu_formatter_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_formatter(this: *mut Self, value: Tagged_Managed_ListFormatter, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_formatter_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_ListFormatter(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSListFormat_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSListFormat_Flags) {
        internal_SmiBitFieldMember_Flags_f9c6d::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_style(this: *mut Self, style: JSListFormat_Style) {
        Self::set_flags(this, Self::flags(this).with_style(style));
    }

    #[inline]
    pub unsafe fn style(this: *const Self) -> JSListFormat_Style { Self::flags(this).style() }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: JSListFormat_Type) {
        Self::set_flags(this, Self::flags(this).with_type(type_));
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> JSListFormat_Type { Self::flags(this).type_() }
}

pub unsafe fn GetIcuWidth(style: JSListFormat_Style) -> UListFormatterWidth {
    match style {
        js_list_format_style::LONG => return ULISTFMT_WIDTH_WIDE,
        js_list_format_style::SHORT => return ULISTFMT_WIDTH_SHORT,
        js_list_format_style::NARROW => return ULISTFMT_WIDTH_NARROW,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GetIcuType(type_: JSListFormat_Type) -> UListFormatterType {
    match type_ {
        js_list_format_type::CONJUNCTION => return ULISTFMT_TYPE_AND,
        js_list_format_type::DISJUNCTION => return ULISTFMT_TYPE_OR,
        js_list_format_type::UNIT => return ULISTFMT_TYPE_UNITS,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSListFormat {
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSListFormat {
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSListFormat::new_JSListFormat(DirectHandle_JSListFormat::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle_JSReceiver::new();
        if !GetOptionsObject(isolate, input_options, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSListFormat::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSListFormat::new();
        }
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        // 10. Let r be ResolveLocale(%ListFormat%.[[AvailableLocales]],
        // requestedLocales, opt, undefined, localeData).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::large_temp!(t_1, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_82420(t_2.p());
                    t_2.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_1.live(), r)
        } {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSListFormat::new_NullMaybeType(kNullMaybe);
        }
        let locale_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const (*r).locale),
            allocation_type::kYoung,
        ));
        // 12. Let t be GetOption(options, "type", "string", «"conjunction",
        //    "disjunction", "unit"», "conjunction").
        let maybe_type = internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_336e5(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::type_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
                string_view { __data_: c"conjunction".as_ptr(), __size_: 11 },
                string_view { __data_: c"disjunction".as_ptr(), __size_: 11 },
                string_view { __data_: c"unit".as_ptr(), __size_: 4 },
            ])),
            __Cr_span_const_Type_3553e::new_Type_3(&array_Type_3 {
                __elems_: [
                    js_list_format_type::CONJUNCTION,
                    js_list_format_type::DISJUNCTION,
                    js_list_format_type::UNIT,
                ],
            }),
            __Cr_optional_Type_513de::new_Type_0(js_list_format_type::CONJUNCTION),
        );
        if maybe_type.IsEmpty() {
            return MaybeDirectHandle_JSListFormat::new();
        }
        let type_enum = v8_Maybe_Type_a4402::FromJust(&raw const maybe_type);
        // 14. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_8cc2c(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::style_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
                string_view { __data_: c"long".as_ptr(), __size_: 4 },
                string_view { __data_: c"short".as_ptr(), __size_: 5 },
                string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
            ])),
            __Cr_span_const_Style_b75b0::new_Style_3(&__Cr_array_Style_3_afd1e {
                __elems_: [js_list_format_style::LONG, js_list_format_style::SHORT, js_list_format_style::NARROW],
            }),
            __Cr_optional_Style_4e55c::new_Style_0(js_list_format_style::LONG),
        );
        if maybe_style.IsEmpty() {
            return MaybeDirectHandle_JSListFormat::new();
        }
        let style_enum = v8_Maybe_Style_93f63::FromJust(&raw const maybe_style);
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut formatter = shared_ptr_ListFormatter::new_ListFormatter_0(createInstance_UListFormatterType(
            icu_locale,
            GetIcuType(type_enum),
            GetIcuWidth(style_enum),
            &raw mut status,
        ));
        let _formatter = rt::guard(&raw mut formatter);
        if U_FAILURE(status) != 0 || op_eq_ListFormatter(formatter, std::ptr::null_mut::<rt::c_void>()) {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSListFormat::new_NullMaybeType(kNullMaybe);
        }
        let managed_formatter = Managed_ListFormatter::From(
            isolate,
            0,
            shared_ptr_ListFormatter::__Cr_new_shared_ptr_ListFormatter_ref_6a8fd(&raw mut formatter),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let list_format = DirectHandle_JSListFormat::new_JSListFormat(Cast_JSListFormat_JSObject_Handle(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_flags(list_format.op_arrow().op_arrow().op_arrow(), JSListFormat_Flags::new(0));
        Self::set_icu_formatter(
            list_format.op_arrow().op_arrow().op_arrow(),
            managed_formatter.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // 11. Set listFormat.[[Locale]] to r.[[Locale]].
        Self::set_locale(list_format.op_arrow().op_arrow().op_arrow(), locale_str.op_deref(), UPDATE_WRITE_BARRIER);
        // 13. Set listFormat.[[Type]] to t.
        Self::set_type(list_format.op_arrow().op_arrow().op_arrow(), type_enum);
        // 15. Set listFormat.[[Style]] to s.
        Self::set_style(list_format.op_arrow().op_arrow().op_arrow(), style_enum);
        MaybeDirectHandle_JSListFormat::new_JSListFormat(list_format)
    }

    // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, format: DirectHandle_JSListFormat) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // 5.  For each row of Table 1, except the header row, do
        //  Table 1: Resolved Options of ListFormat Instances
        //  Internal Slot    Property
        //  [[Locale]]       "locale"
        //  [[Type]]         "type"
        //  [[Style]]        "style"
        let locale = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::locale(format.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(locale),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::type_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String_(Self::TypeAsString(format.op_arrow().op_arrow().op_arrow(), isolate)),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::style_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String_(Self::StyleAsString(format.op_arrow().op_arrow().op_arrow(), isolate)),
            NONE,
        );
        // 6. Return options.
        result
    }

    pub unsafe fn StyleAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::style(this) {
            js_list_format_style::LONG => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::long_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            js_list_format_style::SHORT => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::short_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            js_list_format_style::NARROW => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::narrow_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TypeAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::type_(this) {
            js_list_format_type::CONJUNCTION => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::conjunction_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            js_list_format_type::DISJUNCTION => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::disjunction_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            js_list_format_type::UNIT => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

// Extract String from FixedArray into array of UnicodeString
pub unsafe fn ToUnicodeStringArray(
    ret: *mut Maybe_vector_UnicodeString,
    isolate: *mut Isolate,
    array: DirectHandle_FixedArray,
) {
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let mut result = vector_UnicodeString::new();
    let _result = rt::guard(&raw mut result);
    for i in 0..length {
        let item = Handle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let mut item_str = Cast_String__Object_Handle(item, SourceLocation::CurrentIfDebug());
        if !String_::IsFlat(item_str.op_arrow().op_arrow()) {
            item_str = String_::Flatten_String__Handle(isolate, item_str, allocation_type::kYoung);
        }
        {
            rt::large_temp!(t_1, UnicodeString);
            Intl::ToICUUnicodeString(t_1.p(), isolate, DirectHandle_String_::new_String_(item_str), 0);
            vector_UnicodeString::__Cr_push_back_UnicodeString_ref_f58c9(&raw mut result, t_1.live());
        }
    }
    Just_vector_UnicodeString(ret, &raw const result);
}

pub unsafe fn FormatListCommon_JSArray(
    isolate: *mut Isolate,
    format: DirectHandle_JSListFormat,
    list: DirectHandle_FixedArray,
    formatToResult: *const __Cr_function_fn_8e027,
) -> MaybeDirectHandle_JSArray {
    let mut maybe_array = rt::room!(Maybe_vector_UnicodeString);
    ToUnicodeStringArray(&raw mut maybe_array, isolate, list);
    let _maybe_array = rt::guard(&raw mut maybe_array);
    if Maybe_vector_UnicodeString::IsEmpty(&raw const maybe_array) {
        return MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(DirectHandle_JSArray::new());
    }
    let mut array = rt::room!(vector_UnicodeString);
    Maybe_vector_UnicodeString::FromJust(&raw mut array, &raw const maybe_array);
    let _array = rt::guard(&raw mut array);
    let mut formatter =
        Managed_ListFormatter::ptr(JSListFormat::icu_formatter(format.op_arrow().op_arrow().op_arrow()).op_arrow());
    let _formatter = rt::guard(&raw mut formatter);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedList);
    formatStringsToValue(
        &raw mut formatted,
        Managed_ListFormatter_Ptr::op_arrow(&raw mut formatter),
        vector_UnicodeString::data(&raw mut array),
        vector_UnicodeString::size(&raw const array) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(&raw mut formatted);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    __Cr_function_fn_8e027::call(formatToResult, isolate, &raw const formatted.base)
}

pub unsafe fn FormatListCommon_String_(
    isolate: *mut Isolate,
    format: DirectHandle_JSListFormat,
    list: DirectHandle_FixedArray,
    formatToResult: *const __Cr_function_fn_f0760,
) -> MaybeDirectHandle_String_ {
    let mut maybe_array = rt::room!(Maybe_vector_UnicodeString);
    ToUnicodeStringArray(&raw mut maybe_array, isolate, list);
    let _maybe_array = rt::guard(&raw mut maybe_array);
    if Maybe_vector_UnicodeString::IsEmpty(&raw const maybe_array) {
        return MaybeDirectHandle_String_::new_String__DirectHandle_String_(DirectHandle_String_::new());
    }
    let mut array = rt::room!(vector_UnicodeString);
    Maybe_vector_UnicodeString::FromJust(&raw mut array, &raw const maybe_array);
    let _array = rt::guard(&raw mut array);
    let mut formatter =
        Managed_ListFormatter::ptr(JSListFormat::icu_formatter(format.op_arrow().op_arrow().op_arrow()).op_arrow());
    let _formatter = rt::guard(&raw mut formatter);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut formatted = rt::room!(FormattedList);
    formatStringsToValue(
        &raw mut formatted,
        Managed_ListFormatter_Ptr::op_arrow(&raw mut formatter),
        vector_UnicodeString::data(&raw mut array),
        vector_UnicodeString::size(&raw const array) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(&raw mut formatted);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    __Cr_function_fn_f0760::call(formatToResult, isolate, &raw const formatted.base)
}

pub unsafe fn IcuFieldIdToType(isolate: *mut Isolate, field_id: i32) -> DirectHandle_String_ {
    match field_id {
        0 /* ULISTFMT_LITERAL_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::literal_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        1 /* ULISTFMT_ELEMENT_FIELD */ => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::element_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

// A helper function to convert the FormattedList to a
// MaybeHandle<JSArray> for the implementation of formatToParts.
pub unsafe fn FormattedListToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> MaybeDirectHandle_JSArray {
    let array = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
        Isolate::factory(isolate),
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let mut cfpos = rt::room!(ConstrainedFieldPosition);
    icu_78_ctor_c9fb0(&raw mut cfpos);
    let _cfpos = rt::guard(&raw mut cfpos);
    constrainCategory(&raw mut cfpos, UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(string, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    let mut substring = DirectHandle_String_::new();
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(
        formatted,
        &raw mut cfpos,
        &raw mut status,
    ) != 0
        && U_SUCCESS(status) != 0
    {
        if !Intl::ToString_i32(
            isolate,
            string,
            ConstrainedFieldPosition::getStart(&raw const cfpos),
            ConstrainedFieldPosition::getLimit(&raw const cfpos),
        )
        .To_String_(&raw mut substring)
        {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        Intl::AddElement(
            isolate,
            array,
            index as u32,
            IcuFieldIdToType(isolate, ConstrainedFieldPosition::getField(&raw const cfpos)),
            substring,
        );
        index = index.wrapping_add(1);
    }
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array.op_deref()));
    MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(array)
}

impl JSListFormat {
    // https://tc39.es/ecma402/#sec-formatlist
    pub unsafe fn FormatList(
        isolate: *mut Isolate,
        format: DirectHandle_JSListFormat,
        list: DirectHandle_FixedArray,
    ) -> MaybeDirectHandle_String_ {
        rt::large_temp!(t_1, __Cr_function_fn_f0760);
        __Cr_function_fn_f0760::ctor_fn_void(t_1.p(), Some(Intl::FormattedToString));
        FormatListCommon_String_(isolate, format, list, t_1.live())
    }

    // ecma42 https://tc39.es/ecma262/#sec-formatlisttoparts
    pub unsafe fn FormatListToParts(
        isolate: *mut Isolate,
        format: DirectHandle_JSListFormat,
        list: DirectHandle_FixedArray,
    ) -> MaybeDirectHandle_JSArray {
        rt::large_temp!(t_1, __Cr_function_fn_8e027);
        __Cr_function_fn_8e027::ctor_fn_void(t_1.p(), Some(FormattedListToJSArray));
        FormatListCommon_JSArray(isolate, format, list, t_1.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckListPattern {
    pub _empty: u8,
}

impl CheckListPattern {
    #[inline]
    pub unsafe fn key() -> *const i8 { c"listPattern".as_ptr() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

impl JSListFormat {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        Intl_AvailableLocales_CheckListPattern::Get(LazyInstanceImpl_82f4::Pointer(
            JSListFormat_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSListFormat_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_82f4> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSListFormat {
    pub base: JSObject,
    pub locale_: TaggedMember_String_,
    pub icu_formatter_: TaggedMember_Foreign,
    pub flags_: internal_SmiBitFieldMember_Flags_f9c6d,
}

// Style: identifying the relative time format style used.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
pub type JSListFormat_Style = i32;
pub mod js_list_format_style {
    pub const LONG: i32 = 0;
    pub const SHORT: i32 = 1;
    pub const NARROW: i32 = 2;
}

// Type: identifying the list of types used.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
pub type JSListFormat_Type = i32;
pub mod js_list_format_type {
    pub const CONJUNCTION: i32 = 0;
    pub const DISJUNCTION: i32 = 1;
    pub const UNIT: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSListFormat_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_61535,
}

impl JSListFormat_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_61535::new(p1) } }

    #[inline]
    pub unsafe fn style(self) -> JSListFormat_Style { self.base.get_BitField_Style_0_2() }

    #[inline]
    pub unsafe fn with_style(self, value: JSListFormat_Style) -> Self { self.base.with_BitField_Style_0_2(value) }

    #[inline]
    pub unsafe fn type_(self) -> JSListFormat_Type { self.base.get_BitField_Type_2_2() }

    #[inline]
    pub unsafe fn with_type(self, value: JSListFormat_Type) -> Self { self.base.with_BitField_Type_2_2(value) }
}

impl JSListFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
