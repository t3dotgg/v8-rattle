// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-list-format-inl.h, src/objects/js-list-format.cc, src/objects/js-list-format.h

use crate::imports::{
    constrainCategory, createInstance_UListFormatterType, formatStringsToValue, icu_78_ctor_Locale_ref_4c688,
    icu_78_ctor_c9fb0,
};
use crate::include::v8_internal::kIcuListFormatterTag;
use crate::include::v8_maybe::{Just_vector_UnicodeString, Maybe, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_3d7ed, __Cr_function_fn_8e027, __Cr_function_fn_f0760};
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_UnicodeString, vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValue_vtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::{FormattedList, ListFormatter};
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_LIST;
use crate::lib::third_party::icu::source::i18n::unicode::ulistformatter::{
    ULISTFMT_ELEMENT_FIELD, ULISTFMT_LITERAL_FIELD, ULISTFMT_TYPE_AND, ULISTFMT_TYPE_OR, ULISTFMT_TYPE_UNITS,
    ULISTFMT_WIDTH_NARROW, ULISTFMT_WIDTH_SHORT, ULISTFMT_WIDTH_WIDE, UListFormatterField, UListFormatterType,
    UListFormatterWidth,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BitField_SideEffectType_2_2, BitField_i32_0_2, base_kShift_185f4, base_kShift_e82a8};
use crate::src::base::lazy_instance::LazyInstanceImpl_82f4;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::array::to_array_const_string_view_3;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, Intl_AvailableLocales, Intl_ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{GetOptionsObject, GetStringOption_span_const_string_view};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Managed_ListFormatter, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember_Foreign, TaggedMember_String_};

impl JSListFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// ListFormat accessors.
    #[inline]
    pub unsafe fn locale(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).locale_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_locale(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).locale_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_formatter(this: *const Self) -> Tagged_Managed_ListFormatter {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<ListFormatter>>(
            (*this).icu_formatter_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_formatter(this: *mut Self, value: Tagged_Managed_ListFormatter, mode: WriteBarrierMode) {
        TaggedMember_Foreign::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_formatter_,
            &raw mut (*this).base.base.base,
            internal_Tagged_c3d49::<Foreign, Tagged_HeapObject>::internal_new_T_768_2b277::<Managed<ListFormatter>>(
                value,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSListFormat_Flags { (*this).flags_.internal_load_const_b6351() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSListFormat_Flags) {
        SmiBitFieldMember::<JSListFormat_Flags>::internal_store_Flags_7d7a7(&raw mut (*this).flags_, value);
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
    /// Creates relative time format object with properties derived from input
    /// locales and options.
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle::<JSReceiver>::new();
        // 4. Let options be GetOptionsObject(_options_).
        if !GetOptionsObject(isolate, input_options, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Note: No need to create a record. It's not observable.
        // 6. Let opt be a new Record.

        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        // 10. Let r be ResolveLocale(%ListFormat%.[[AvailableLocales]],
        // requestedLocales, opt, undefined, localeData).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::temp!(t_1, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::ctor(t_2.p());
                    t_2.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_1.live(), r)
        } {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let locale_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(&raw const (*r).locale),
                allocation_type::kYoung,
            ),
        );
        // 12. Let t be GetOption(options, "type", "string", «"conjunction",
        //    "disjunction", "unit"», "conjunction").
        let maybe_type = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"conjunction".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"disjunction".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"unit".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [
                    js_list_format_type::CONJUNCTION,
                    js_list_format_type::DISJUNCTION,
                    js_list_format_type::UNIT,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_list_format_type::CONJUNCTION),
        );
        if maybe_type.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let type_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_type);
        // 14. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_style_string_b38fd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"narrow".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [js_list_format_style::LONG, js_list_format_style::SHORT, js_list_format_style::NARROW],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_list_format_style::LONG),
        );
        if maybe_style.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let style_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_style);
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status = U_ZERO_ERROR;
        let mut formatter =
            shared_ptr::<ListFormatter, *mut ListFormatter>::new_ListFormatter_0(createInstance_UListFormatterType(
                icu_locale,
                GetIcuType(type_enum),
                GetIcuWidth(style_enum),
                &raw mut status,
            ));
        let _formatter = rt::guard(&raw mut formatter);
        if U_FAILURE(status) != 0
            || __Cr_op_eq_T_mutrtcvoid_1005_5d793::<ListFormatter>(formatter, std::ptr::null_mut::<rt::c_void>())
        {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_3), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let managed_formatter = Managed::<ListFormatter>::From_shared_ptr_ListFormatter(
            isolate,
            0,
            shared_ptr::<ListFormatter, *mut ListFormatter>::__Cr_new_T_8c1f9(&raw mut formatter),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let list_format =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(list_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), JSListFormat_Flags::new(0));
        Self::set_icu_formatter(
            list_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_formatter.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 11. Set listFormat.[[Locale]] to r.[[Locale]].
        Self::set_locale(
            list_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 13. Set listFormat.[[Type]] to t.
        Self::set_type(list_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), type_enum);
        // 15. Set listFormat.[[Style]] to s.
        Self::set_style(list_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(), style_enum);
        MaybeDirectHandle::<Self>::new_T_259::<Self>(list_format)
    }

    /// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // 5.  For each row of Table 1, except the header row, do
        //  Table 1: Resolved Options of ListFormat Instances
        //  Internal Slot    Property
        //  [[Locale]]       "locale"
        //  [[Type]]         "type"
        //  [[Style]]        "style"
        let locale = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(locale),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Self::TypeAsString(
                format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
            )),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_style_string_b38fd(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Self::StyleAsString(
                format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
            )),
            NONE,
        );
        // 6. Return options.
        result
    }

    pub unsafe fn StyleAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::style(this) {
            js_list_format_style::LONG => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_long_string_3756f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_list_format_style::SHORT => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_short_string_8b845(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_list_format_style::NARROW => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_narrow_string_dcee5(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TypeAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::type_(this) {
            js_list_format_type::CONJUNCTION => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_conjunction_string_d1fd7(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_list_format_type::DISJUNCTION => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_disjunction_string_33cf5(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_list_format_type::UNIT => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_unit_string_039e9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// Extract String from FixedArray into array of UnicodeString
pub unsafe fn ToUnicodeStringArray(
    ret: *mut Maybe<vector_UnicodeString>,
    isolate: *mut Isolate,
    array: DirectHandle<FixedArray>,
) {
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let mut result = vector_UnicodeString::new();
    let _result = rt::guard(&raw mut result);
    for i in 0..length {
        let item = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let mut item_str =
            internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(item, SourceLocation::CurrentIfDebug());
        if !String_::IsFlat(item_str.internal_op_arrow_const_e867b().op_arrow()) {
            item_str = String_::Flatten_String__Handle(isolate, item_str, allocation_type::kYoung);
        }
        {
            rt::temp!(t_1, UnicodeString);
            Intl::ToICUUnicodeString(t_1.p(), isolate, DirectHandle::<String_>::internal_new_T_674_f08ef(item_str), 0);
            vector_UnicodeString::__Cr_push_back_UnicodeString_ref_f58c9(&raw mut result, t_1.live());
        }
    }
    Just_vector_UnicodeString(ret, &raw const result);
}

pub unsafe fn FormatListCommon<T: Copy>(
    isolate: *mut Isolate,
    format: DirectHandle<JSListFormat>,
    list: DirectHandle<FixedArray>,
    formatToResult: *const __Cr_function_3d7ed<*mut Isolate, *const FormattedValue, MaybeDirectHandle<T>>,
) -> MaybeDirectHandle<T> {
    rt::local!(maybe_array, Maybe<vector_UnicodeString>);
    ToUnicodeStringArray(maybe_array, isolate, list);
    let _maybe_array = rt::guard(maybe_array);
    if Maybe::<vector_UnicodeString>::v8_IsEmpty_const_0dcf9(maybe_array) {
        return MaybeDirectHandle::<T>::new_T_259::<T>(DirectHandle::<T>::new());
    }
    let mut array = rt::room!(vector_UnicodeString);
    Maybe::<vector_UnicodeString>::v8_FromJust_const_e1ee5(&raw mut array, maybe_array);
    let _array = rt::guard(&raw mut array);
    let mut formatter = Managed::<ListFormatter>::ptr::<{ kIcuListFormatterTag }>(
        JSListFormat::icu_formatter(format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    );
    let _formatter = rt::guard(&raw mut formatter);
    let mut status = U_ZERO_ERROR;
    rt::local!(formatted, FormattedList);
    formatStringsToValue(
        formatted,
        Managed_Ptr::<ListFormatter>::op_arrow(&raw mut formatter),
        vector_UnicodeString::data(&raw mut array),
        vector_UnicodeString::size(&raw const array) as i32,
        &raw mut status,
    );
    let _formatted = rt::guard(formatted);
    if U_FAILURE(status) != 0 {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<T>::new_NullMaybeType(kNullMaybe);
    }
    __Cr_function_3d7ed::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<T>>::__Cr_call_T_T_const_041fd(
        formatToResult,
        isolate,
        formatted as *const FormattedValue,
    )
}

pub unsafe fn IcuFieldIdToType(isolate: *mut Isolate, field_id: i32) -> DirectHandle<String_> {
    match field_id as UListFormatterField {
        ULISTFMT_LITERAL_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_literal_string_b2953(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        ULISTFMT_ELEMENT_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_element_string_0193b(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

/// A helper function to convert the FormattedList to a
/// MaybeHandle<JSArray> for the implementation of formatToParts.
pub unsafe fn FormattedListToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> MaybeDirectHandle<JSArray> {
    let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        Isolate::factory(isolate),
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    rt::local!(cfpos, ConstrainedFieldPosition);
    icu_78_ctor_c9fb0(cfpos);
    let _cfpos = rt::guard(cfpos);
    constrainCategory(cfpos, UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    let mut substring = DirectHandle::<String_>::new();
    while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(formatted, cfpos, &raw mut status) != 0
        && U_SUCCESS(status) != 0
    {
        if !Intl::ToString_i32(
            isolate,
            string,
            ConstrainedFieldPosition::getStart(cfpos),
            ConstrainedFieldPosition::getLimit(cfpos),
        )
        .internal_To_T_const_289_0bbc7(&raw mut substring)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        Intl::AddElement(
            isolate,
            array,
            index as u32,
            IcuFieldIdToType(isolate, ConstrainedFieldPosition::getField(cfpos)),
            substring,
        );
        index = index.wrapping_add(1);
    }
    if U_FAILURE(status) != 0 {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    JSObject::ValidateElements(
        isolate,
        internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSArray>(
            array.internal_op_deref_const_6bcd5(),
        ),
    );
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(array)
}

impl JSListFormat {
    /// https://tc39.es/ecma402/#sec-formatlist
    pub unsafe fn FormatList(
        isolate: *mut Isolate,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<String_> {
        rt::temp!(t_1, __Cr_function_fn_f0760);
        __Cr_function_fn_f0760::__Cr_ctor_fn_void_fn_647_003b1(t_1.p(), Some(Intl::FormattedToString));
        FormatListCommon::<String_>(isolate, format, list, t_1.live())
    }

    /// ecma42 https://tc39.es/ecma262/#sec-formatlisttoparts
    pub unsafe fn FormatListToParts(
        isolate: *mut Isolate,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<JSArray> {
        rt::temp!(t_1, __Cr_function_fn_8e027);
        __Cr_function_fn_8e027::__Cr_ctor_fn_void_fn_647_abc7f(t_1.p(), Some(FormattedListToJSArray));
        FormatListCommon::<JSArray>(isolate, format, list, t_1.live())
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
        Intl_AvailableLocales::<CheckListPattern>::Get(LazyInstanceImpl_82f4::base_Pointer_24896(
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
    pub flags_: SmiBitFieldMember<JSListFormat_Flags>,
}

/// Style: identifying the relative time format style used.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
pub type JSListFormat_Style = i32;
pub mod js_list_format_style {
    /// Everything spelled out.
    pub const LONG: i32 = 0;
    /// Abbreviations used when possible.
    pub const SHORT: i32 = 1;
    /// Use the shortest possible form.
    pub const NARROW: i32 = 2;
}

/// Type: identifying the list of types used.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
pub type JSListFormat_Type = i32;
pub mod js_list_format_type {
    /// for "and"-based lists (e.g., "A, B and C")
    pub const CONJUNCTION: i32 = 0;
    /// for "or"-based lists (e.g., "A, B or C"),
    pub const DISJUNCTION: i32 = 1;
    /// for lists of values with units (e.g., "5 pounds, 12 ounces").
    pub const UNIT: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSListFormat_Flags {
    pub base: BitFieldGroup<JSListFormat_Flags, u32>,
}

impl JSListFormat_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn style(self) -> JSListFormat_Style {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_d9391 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_style(self, value: JSListFormat_Style) -> Self {
        self.base
            .internal_with_T_const_70_2f49d::<0, { BitField_i32_0_2::base_kMask_d9391 }, { base_kShift_185f4 }>(value)
    }

    #[inline]
    pub unsafe fn type_(self) -> JSListFormat_Type {
        self.base.internal_get_const_64_83e79::<2, 2, { BitField_SideEffectType_2_2::base_kMask_15a0f }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn with_type(self, value: JSListFormat_Type) -> Self {
        self.base.internal_with_T_const_70_2f49d::<2, { BitField_SideEffectType_2_2::base_kMask_15a0f }, { base_kShift_e82a8 }>(value)
    }
}

impl JSListFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
