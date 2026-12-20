// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-locale-inl.h, src/objects/js-locale.cc, src/objects/js-locale.h

use crate::imports::{
    addLikelySubtags, build, canonicalize, createFromName, createTimeZoneIDEnumeration,
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, getBaseName, getCountry, getDefaultHourCycle, getFirstDayOfWeek, getLanguage,
    getScript, getVariant, icu_78_clone_const_19204, icu_78_createInstance_Locale_ref_UErrorCode_ref_4e055,
    icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42, icu_78_ctor_00728, icu_78_ctor_Locale_ref_4c688,
    icu_78_ctor_i8_ptr_0e3bd, icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_3051f,
    icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3, icu_78_getName_const_1aa0f,
    icu_78_op_assign_Locale_ref_38e3d, icu_78_op_assign_Locale_ref_b9a73, isRightToLeft, minimizeSubtags, setLanguage,
    setLanguageTag, setLocale, setRegion, setScript, setUnicodeLocaleKeyword, setVariant, strcmp, uloc_toLegacyKey_78,
    uloc_toLegacyType_78, uloc_toUnicodeLocaleType_78,
};
use crate::include::v8_maybe::{
    Just_ShouldThrow_148, Just_bool_148, Maybe_bool, Maybe_string, Maybe_string_view, Nothing_bool, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_Locale;
use crate::lib::ctype::{tolower, toupper};
use crate::lib::set::set_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_FAILURE, U_ILLEGAL_ARGUMENT_ERROR, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, Calendar_EDaysOfWeek, Calendar_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_SUNDAY, UCAL_WEEKDAY, UCAL_ZONE_TYPE_CANONICAL, UCalendarDaysOfWeek,
};
use crate::lib::third_party::icu::source::i18n::unicode::udat::{
    UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24,
};
use crate::src::base::bounds::{IsInRange_i8_i8, IsInRange_usize_usize};
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{AllocationHint, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__algorithm::transform::{transform_1ff2, transform_728d, transform_813c};
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_2cd9a, __Cr_function_fn_42813};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator, unique_ptr_StringEnumeration,
};
use crate::src::copies::lib::__optional::optional::optional_string_view;
use crate::src::copies::lib::__vector::vector::vector_string_view;
use crate::src::copies::lib::array::{array_OptionData_7, array_ValueAndType_8, array_string_view_3, array_string_view_4};
use crate::src::copies::lib::span::{span_const_string_view, span_string_view};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_JSArray, DirectHandle_JSFunction,
    DirectHandle_JSLocale, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_String_, Handle_InternalizedString,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSLocale, MaybeDirectHandle_JSObject, MaybeDirectHandle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_FixedArray_FixedArray_Handle, Cast_JSLocale_JSObject_Handle, Cast_Managed_Locale_Foreign_Tagged,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed_Locale, Managed_Locale_Ptr};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{GetBoolOption, GetStringOption, GetStringOption_string_view};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Foreign, Tagged_Managed_Locale, Tagged_Object};
use crate::src::objects::tagged_field::TaggedMember_Foreign;

impl JSLocale {
    #[inline]
    pub unsafe fn icu_locale(this: *const Self) -> Tagged_Managed_Locale {
        Cast_Managed_Locale_Foreign_Tagged((*this).icu_locale_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_locale(this: *mut Self, value: Tagged_Managed_Locale, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_locale_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_Locale(value),
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionData {
    pub object_key: rt::MemberFn,
    pub key: *const i8,
    pub possible_values: span_const_string_view,
    pub is_bool_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueAndType {
    pub value: *const i8,
    pub type_: *const i8,
}

// Inserts tags from options into locale string.
pub unsafe fn InsertOptionsIntoLocale(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    builder: *mut LocaleBuilder,
) -> Maybe_bool {
    let empty_values = span_string_view::new();
    let kOptionToUnicodeTagMap = array_OptionData_7 {
        __elems_: [
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::calendar_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"ca".as_ptr(),
                possible_values: span_const_string_view::new_string_view_18446744073709551615(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::collation_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"co".as_ptr(),
                possible_values: span_const_string_view::new_string_view_18446744073709551615(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::firstDayOfWeek_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"fw".as_ptr(),
                possible_values: span_const_string_view::new_string_view_18446744073709551615(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::hourCycle_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"hc".as_ptr(),
                possible_values: span_const_string_view::new_string_view_4(
                    InsertOptionsIntoLocale_hour_cycle_values.p(),
                ),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::caseFirst_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"kf".as_ptr(),
                possible_values: span_const_string_view::new_string_view_3(
                    InsertOptionsIntoLocale_case_first_values.p(),
                ),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::numeric_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"kn".as_ptr(),
                possible_values: span_const_string_view::new_string_view_18446744073709551615(empty_values),
                is_bool_value: true,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase_Factory::numberingSystem_string
                        as unsafe fn(*mut FactoryBase_Factory) -> Handle_InternalizedString,
                ),
                key: c"nu".as_ptr(),
                possible_values: span_const_string_view::new_string_view_18446744073709551615(empty_values),
                is_bool_value: false,
            },
        ],
    };
    for option_to_bcp47 in rt::each(
        array_OptionData_7::begin(&raw const kOptionToUnicodeTagMap).__i_,
        array_OptionData_7::end(&raw const kOptionToUnicodeTagMap).__i_,
    ) {
        let mut value_bool: bool = false;
        let this_1 = Isolate::factory(isolate);
        let name = DirectHandle_String_::new_InternalizedString((*option_to_bcp47)
            .object_key
            .get::<unsafe fn(*mut Factory) -> Handle_InternalizedString, _>(
            this_1,
        )((*option_to_bcp47).object_key.adjust(this_1)));
        let mut found: bool = false;
        let mut value_str = string_view::__Cr_new_41bb1();
        let mut owned = rt::room!(string);
        string::ctor(&raw mut owned);
        let _owned = rt::guard(&raw mut owned);
        if (*option_to_bcp47).is_bool_value {
            if !Maybe_bool::To(
                &GetBoolOption(isolate, options, name, c"locale".as_ptr(), &raw mut value_bool),
                &raw mut found,
            ) {
                return Maybe_bool::new();
            }
        } else if (*option_to_bcp47).possible_values.empty() {
            // We just wish to fetch the string
            let mut output = DirectHandle_String_::new();
            if !Maybe_bool::To(
                &GetStringOption(isolate, options, name, c"locale".as_ptr(), &raw mut output),
                &raw mut found,
            ) {
                return Maybe_bool::new();
            }
            if found {
                {
                    rt::temp!(t_2, string);
                    String_::ToStdString(t_2.p(), output.op_arrow().op_arrow().op_arrow());
                    string::__Cr_op_assign_string_ref_7549b(&raw mut owned, t_2.live())
                };
                value_str = string::to_string_view(&raw const owned);
            }
        } else {
            if !Maybe_string_view::To(
                &GetStringOption_string_view(
                    isolate,
                    options,
                    name,
                    c"locale".as_ptr(),
                    (*option_to_bcp47).possible_values,
                    (*option_to_bcp47).possible_values,
                    optional_string_view::new_string_view_0(string_view::__Cr_new_41bb1()),
                ),
                &raw mut value_str,
            ) {
                return Maybe_bool::new();
            }
            if !value_str.__Cr_empty_const_13357() {
                found = true;
            }
        }
        // TODO(cira): Use fallback value if value is not found to make
        // this spec compliant.
        if !found {
            continue;
        }
        let mut type_: *const i8 = value_str.__Cr_data_const_6cc5d();
        if strcmp((*option_to_bcp47).key, c"fw".as_ptr()) == 0 {
            for value_to_type in rt::each(
                array_ValueAndType_8::begin(InsertOptionsIntoLocale_kFirstDayValuesAndTypes.p()).__i_,
                array_ValueAndType_8::end(InsertOptionsIntoLocale_kFirstDayValuesAndTypes.p()).__i_,
            ) {
                if strcmp(type_, (*value_to_type).value) == 0 {
                    type_ = (*value_to_type).type_;
                    break;
                }
            }
        } else if (*option_to_bcp47).is_bool_value {
            type_ = if value_bool { c"true".as_ptr() } else { c"false".as_ptr() };
        }
        // Overwrite existing, or insert new key-value to the locale string.
        if uloc_toLegacyType_78(uloc_toLegacyKey_78((*option_to_bcp47).key), type_).is_null() {
            return Just_bool_148(false);
        }
        setUnicodeLocaleKeyword(
            builder,
            {
                let mut v_3 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_3, (*option_to_bcp47).key);
                v_3
            },
            {
                let mut v_4 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_4, type_);
                v_4
            },
        );
    }
    Just_bool_148(true)
}

pub static InsertOptionsIntoLocale_hour_cycle_values: rt::Const<array_string_view_4> =
    rt::Const::new(array_string_view_4 {
        __elems_: [
            string_view { __data_: c"h11".as_ptr(), __size_: 3 },
            string_view { __data_: c"h12".as_ptr(), __size_: 3 },
            string_view { __data_: c"h23".as_ptr(), __size_: 3 },
            string_view { __data_: c"h24".as_ptr(), __size_: 3 },
        ],
    });

pub static InsertOptionsIntoLocale_case_first_values: rt::Const<array_string_view_3> =
    rt::Const::new(array_string_view_3 {
        __elems_: [
            string_view { __data_: c"upper".as_ptr(), __size_: 5 },
            string_view { __data_: c"lower".as_ptr(), __size_: 5 },
            string_view { __data_: c"false".as_ptr(), __size_: 5 },
        ],
    });

pub static InsertOptionsIntoLocale_kFirstDayValuesAndTypes: rt::Const<array_ValueAndType_8> =
    rt::Const::new(array_ValueAndType_8 {
        __elems_: [
            ValueAndType { value: c"0".as_ptr(), type_: c"sun".as_ptr() },
            ValueAndType { value: c"1".as_ptr(), type_: c"mon".as_ptr() },
            ValueAndType { value: c"2".as_ptr(), type_: c"tue".as_ptr() },
            ValueAndType { value: c"3".as_ptr(), type_: c"wed".as_ptr() },
            ValueAndType { value: c"4".as_ptr(), type_: c"thu".as_ptr() },
            ValueAndType { value: c"5".as_ptr(), type_: c"fri".as_ptr() },
            ValueAndType { value: c"6".as_ptr(), type_: c"sat".as_ptr() },
            ValueAndType { value: c"7".as_ptr(), type_: c"sun".as_ptr() },
        ],
    });

pub unsafe fn UnicodeKeywordValue(
    isolate: *mut Isolate,
    locale: DirectHandle_JSLocale,
    key: *const i8,
) -> DirectHandle_Object {
    let mut icu_locale = Managed_Locale::ptr(JSLocale::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
    let _icu_locale = rt::guard(&raw mut icu_locale);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut value = rt::room!(string);
    Locale::getUnicodeKeywordValue_string(
        &raw mut value,
        Managed_Locale_Ptr::op_arrow(&raw mut icu_locale),
        {
            let mut v_1 = rt::room!(StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, key);
            v_1
        },
        &raw mut status,
    );
    let _value = rt::guard(&raw mut value);
    if status == U_ILLEGAL_ARGUMENT_ERROR || string::empty(&raw const value) {
        return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const value, c"yes".as_ptr()) {
        string::op_assign_i8_ptr(&raw mut value, c"true".as_ptr());
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const value, c"true".as_ptr()) && strcmp(key, c"kf".as_ptr()) == 0 {
        return DirectHandle_Object::new_String_(Factory::NewStringFromStaticChars_1(
            Isolate::factory(isolate),
            rt::EMPTY.as_ptr() as *const [i8; 1],
            allocation_type::kYoung,
        ));
    }
    DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        string::c_str(&raw const value),
        allocation_type::kYoung,
    ))
}

pub unsafe fn IsCheckRange(
    str_: string_view,
    min: usize,
    max: usize,
    range_check_func: Option<unsafe fn(i8) -> bool>,
) -> bool {
    if !IsInRange_usize_usize(str_.length(), min, max) {
        return false;
    }
    for i in 0..str_.length() {
        if !rt::known(range_check_func)(*str_.__Cr_op_index_usize_const_fff00(i)) {
            return false;
        }
    }
    true
}

pub unsafe fn IsAlpha(str_: string_view, min: usize, max: usize) -> bool {
    IsCheckRange(str_, min, max, IsAlpha_Lambda::to_fn(&IsAlpha_Lambda { _empty: 0 }))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAlpha_Lambda {
    pub _empty: u8,
}

impl IsAlpha_Lambda {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool {
        IsInRange_i8_i8(c, b'a' as i8, b'z' as i8) || IsInRange_i8_i8(c, b'A' as i8, b'Z' as i8)
    }
}

pub unsafe fn IsDigit(str_: string_view, min: usize, max: usize) -> bool {
    IsCheckRange(str_, min, max, IsDigit_Lambda::to_fn(&IsDigit_Lambda { _empty: 0 }))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsDigit_Lambda {
    pub _empty: u8,
}

impl IsDigit_Lambda {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { IsInRange_i8_i8(c, b'0' as i8, b'9' as i8) }
}

pub unsafe fn IsAlphanum(str_: string_view, min: usize, max: usize) -> bool {
    IsCheckRange(str_, min, max, IsAlphanum_Lambda::to_fn(&IsAlphanum_Lambda { _empty: 0 }))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAlphanum_Lambda {
    pub _empty: u8,
}

impl IsAlphanum_Lambda {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool {
        IsInRange_i8_i8(c, b'a' as i8, b'z' as i8)
            || IsInRange_i8_i8(c, b'A' as i8, b'Z' as i8)
            || IsInRange_i8_i8(c, b'0' as i8, b'9' as i8)
    }
}

pub unsafe fn IsUnicodeLanguageSubtag(value: string_view) -> bool {
    // unicode_language_subtag = alpha{2,3} | alpha{5,8};
    IsAlpha(value, 2, 3) || IsAlpha(value, 5, 8)
}

pub unsafe fn IsUnicodeScriptSubtag(value: string_view) -> bool {
    // unicode_script_subtag = alpha{4} ;
    IsAlpha(value, 4, 4)
}

pub unsafe fn IsUnicodeRegionSubtag(value: string_view) -> bool {
    // unicode_region_subtag = (alpha{2} | digit{3});
    IsAlpha(value, 2, 2) || IsDigit(value, 3, 3)
}

pub unsafe fn IsDigitAlphanum3(value: string_view) -> bool {
    value.length() == 4
        && IsInRange_i8_i8(*value.__Cr_op_index_usize_const_fff00(0), b'0' as i8, b'9' as i8)
        && IsAlphanum(value.__Cr_substr_usize_usize_const_620df(1, usize::MAX), 3, 3)
}

pub unsafe fn IsUnicodeVariantSubtag(value: string_view) -> bool {
    // unicode_variant_subtag = (alphanum{5,8} | digit alphanum{3}) ;
    IsAlphanum(value, 5, 8) || IsDigitAlphanum3(value)
}

pub unsafe fn IsExtensionSingleton(value: string_view) -> bool { IsAlphanum(value, 1, 1) }

pub unsafe fn weekdayFromEDaysOfWeek(eDaysOfWeek: Calendar_EDaysOfWeek) -> i32 {
    if eDaysOfWeek as i32 == Calendar::SUNDAY as i32 { 7 } else { (eDaysOfWeek as i32).wrapping_sub(1) }
}

impl JSLocale {
    // Implemented as iteration instead of recursion to avoid stack overflow for
    // very long input strings.
    pub unsafe fn Is38AlphaNumList(in_: string_view) -> bool {
        let mut value = in_;
        loop {
            let found_dash: usize = value.find(b'-' as i8, 0);
            if found_dash == usize::MAX {
                return IsAlphanum(value, 3, 8);
            }
            if !IsAlphanum(value.__Cr_substr_usize_usize_const_620df(0, found_dash), 3, 8) {
                return false;
            }
            value = value.__Cr_substr_usize_usize_const_620df(found_dash.wrapping_add(1), usize::MAX);
        }
    }

    pub unsafe fn Is3Alpha(value: string_view) -> bool { IsAlpha(value, 3, 3) }

    // TODO(ftang) Replace the following check w/ icu::LocaleBuilder
    // once ICU64 land in March 2019.
    pub unsafe fn StartsWithUnicodeLanguageId(value: string_view) -> bool {
        // unicode_language_id =
        // unicode_language_subtag (sep unicode_script_subtag)?
        //   (sep unicode_region_subtag)? (sep unicode_variant_subtag)* ;
        if value.__Cr_empty_const_13357() {
            return false;
        }
        let mut tokens = vector_string_view::new();
        let _tokens = rt::guard(&raw mut tokens);
        let mut token_start: usize = 0;
        let mut token_end: usize = 0;
        while token_end < value.__Cr_size_const_ed89c() {
            if *value.__Cr_op_index_usize_const_fff00(token_end) as u8 == b'-' {
                vector_string_view::emplace_back_const_i8_ptr_usize(
                    &raw mut tokens,
                    &mut value.__Cr_op_index_usize_const_fff00(token_start),
                    &mut token_end.wrapping_sub(token_start),
                );
                token_start = token_end.wrapping_add(1);
            }
            token_end = token_end.wrapping_add(1);
        }
        if token_start != token_end {
            vector_string_view::emplace_back_const_i8_ptr_usize(
                &raw mut tokens,
                &mut value.__Cr_op_index_usize_const_fff00(token_start),
                &mut token_end.wrapping_sub(token_start),
            );
        }
        // length >= 1
        if !IsUnicodeLanguageSubtag(*vector_string_view::op_index(&raw mut tokens, 0)) {
            return false;
        }
        if vector_string_view::size(&raw const tokens) == 1 {
            return true;
        }
        // length >= 2
        if IsExtensionSingleton(*vector_string_view::op_index(&raw mut tokens, 1)) {
            return true;
        }
        let mut index: usize = 1;
        if IsUnicodeScriptSubtag(*vector_string_view::op_index(&raw mut tokens, index)) {
            index = index.wrapping_add(1);
            if index == vector_string_view::size(&raw const tokens) {
                return true;
            }
        }
        if IsUnicodeRegionSubtag(*vector_string_view::op_index(&raw mut tokens, index)) {
            index = index.wrapping_add(1);
        }
        while index < vector_string_view::size(&raw const tokens) {
            if IsExtensionSingleton(*vector_string_view::op_index(&raw mut tokens, index)) {
                return true;
            }
            if !IsUnicodeVariantSubtag(*vector_string_view::op_index(&raw mut tokens, index)) {
                return false;
            }
            index = index.wrapping_add(1);
        }
        true
    }
}

// Return false if variants contain duplicate elements, invalid delimiters, or
// exceed ICU's maximum variants length (MAX_VARIANTS_LENGTH = 179 in uloc.cpp).
// TODO(olivf, 557076207): Remove once mitigated upstream.
pub unsafe fn IsValidVariants(variants: string_view) -> bool {
    let kMaxVariantsLength: usize = 179;
    if variants.__Cr_empty_const_13357() || variants.length() > kMaxVariantsLength {
        return false;
    }
    // The length of one unicode_variant_subtag is between 4-8. To have
    // duplicate or multiple subtags, the length of the variants need to be >=
    // 4+1+4 = 9.
    if variants.length() >= 9 {
        let mut set = rt::room!(set_string);
        set_string::__Cr_ctor_82420(&raw mut set);
        let _set = rt::guard(&raw mut set);
        let mut start: usize = 0;
        let mut i: usize = 0;
        while i <= variants.length() {
            if i == variants.length() || *variants.__Cr_op_index_usize_const_fff00(i) as u8 == b'-' {
                let mut subtag = rt::room!(string);
                string::ctor_string_view_0(
                    &raw mut subtag,
                    variants.__Cr_substr_usize_usize_const_620df(start, i.wrapping_sub(start)),
                    rt::zeroed!(allocator_i8),
                );
                let _subtag = rt::guard(&raw mut subtag);
                transform_813c(
                    string::begin(&raw mut subtag),
                    string::end(&raw mut subtag),
                    string::begin(&raw mut subtag),
                    IsValidVariants_Lambda { _empty: 0 },
                );
                if !set_string::__Cr_insert_string_ref_b454c(&raw mut set, &raw const subtag).second {
                    return false;
                }
                start = i.wrapping_add(1);
            } else if *variants.__Cr_op_index_usize_const_fff00(i) as u8 == b'_' {
                return false;
            }
            i = i.wrapping_add(1);
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValidVariants_Lambda {
    pub _empty: u8,
}

impl IsValidVariants_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i8 { tolower(c as i32) as i8 }
}

pub unsafe fn ApplyOptionsToTag(
    isolate: *mut Isolate,
    tag: DirectHandle_String_,
    options: DirectHandle_JSReceiver,
    builder: *mut LocaleBuilder,
) -> Maybe_bool {
    if String_::length(tag.op_arrow().op_arrow().op_arrow()) == 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kLocaleNotEmpty)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    let mut bcp47_tag = rt::room!(string);
    String_::ToStdString(&raw mut bcp47_tag, tag.op_arrow().op_arrow().op_arrow());
    let _bcp47_tag = rt::guard(&raw mut bcp47_tag);
    setLanguageTag(builder, StringPiece::new_string_ref(&raw const bcp47_tag));
    // 2. If IsStructurallyValidLanguageTag(tag) is false, throw a RangeError
    // exception.
    if !JSLocale::StartsWithUnicodeLanguageId(string_view::__Cr_new_i8_ptr_1bb49(string::c_str(&raw const bcp47_tag))) {
        return Just_bool_148(false);
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(canonicalized, Locale);
    build(canonicalized, builder, &raw mut status);
    let _canonicalized = rt::guard(canonicalized);
    canonicalize(canonicalized, &raw mut status);
    if U_FAILURE(status) != 0 {
        return Just_bool_148(false);
    }
    setLocale(builder, canonicalized);
    // 3. Let language be ? GetOption(options, "language", "string", undefined,
    // undefined).
    let mut language_str = DirectHandle_String_::new();
    let maybe_language = GetStringOption(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::language_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut language_str,
    );
    if maybe_language.IsEmpty() {
        return Nothing_bool();
    }
    // 4. If language is not undefined, then
    if Maybe_bool::FromJust_const(&raw const maybe_language) {
        let mut language_stdstr = rt::room!(string);
        String_::ToStdString(&raw mut language_stdstr, language_str.op_arrow().op_arrow().op_arrow());
        let _language_stdstr = rt::guard(&raw mut language_stdstr);
        setLanguage(builder, StringPiece::new_string_ref(&raw const language_stdstr));
        {
            rt::large_temp!(t_1, Locale);
            build(t_1.p(), builder, &raw mut status);
            t_1.live()
        };
        // a. If language does not match the unicode_language_subtag production,
        //    throw a RangeError exception.
        if U_FAILURE(status) != 0
            || string::empty(&raw const language_stdstr)
            || IsAlpha(string::to_string_view(&raw const language_stdstr), 4, 4)
        {
            return Just_bool_148(false);
        }
    }
    // 5. Let script be ? GetOption(options, "script", "string", undefined,
    // undefined).
    let mut script_str = DirectHandle_String_::new();
    let maybe_script = GetStringOption(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::script_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut script_str,
    );
    if maybe_script.IsEmpty() {
        return Nothing_bool();
    }
    // 6. If script is not undefined, then
    if Maybe_bool::FromJust_const(&raw const maybe_script) {
        let mut script_stdstr = rt::room!(string);
        String_::ToStdString(&raw mut script_stdstr, script_str.op_arrow().op_arrow().op_arrow());
        let _script_stdstr = rt::guard(&raw mut script_stdstr);
        setScript(builder, StringPiece::new_string_ref(&raw const script_stdstr));
        {
            rt::large_temp!(t_2, Locale);
            build(t_2.p(), builder, &raw mut status);
            t_2.live()
        };
        // a. If script does not match the unicode_script_subtag production, throw
        //    a RangeError exception.
        if U_FAILURE(status) != 0 || string::empty(&raw const script_stdstr) {
            return Just_bool_148(false);
        }
    }
    // 7. Let region be ? GetOption(options, "region", "string", undefined,
    // undefined).
    let mut region_str = DirectHandle_String_::new();
    let maybe_region = GetStringOption(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::region_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut region_str,
    );
    if maybe_region.IsEmpty() {
        return Nothing_bool();
    }
    // 8. If region is not undefined, then
    if Maybe_bool::FromJust_const(&raw const maybe_region) {
        let mut region_stdstr = rt::room!(string);
        String_::ToStdString(&raw mut region_stdstr, region_str.op_arrow().op_arrow().op_arrow());
        let _region_stdstr = rt::guard(&raw mut region_stdstr);
        // a. If region does not match the region production, throw a RangeError
        // exception.
        setRegion(builder, StringPiece::new_string_ref(&raw const region_stdstr));
        {
            rt::large_temp!(t_3, Locale);
            build(t_3.p(), builder, &raw mut status);
            t_3.live()
        };
        if U_FAILURE(status) != 0 || string::empty(&raw const region_stdstr) {
            return Just_bool_148(false);
        }
    }
    // 8. Let variants be ? GetOption(options, "variants", string, empty,
    // GetLocaleVariants(baseName)).
    let mut variants_str = DirectHandle_String_::new();
    let maybe_variants = GetStringOption(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::variants_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut variants_str,
    );
    if maybe_variants.IsEmpty() {
        return Nothing_bool();
    }
    // 9. If variants is not undefined, then
    if Maybe_bool::FromJust_const(&raw const maybe_variants) {
        // a. If variants is the empty String, throw a RangeError exception.
        // b. Let lowerVariants be the ASCII-lowercase of variants.
        let mut variants_stdstr = rt::room!(string);
        String_::ToStdString(&raw mut variants_stdstr, variants_str.op_arrow().op_arrow().op_arrow());
        let _variants_stdstr = rt::guard(&raw mut variants_stdstr);
        // e. If variantSubtags contains any duplicate elements, throw a
        // RangeError exception.
        // Check IsValidVariants before builder->setVariant() so overlong variants
        // do not produce a bogus icu::Locale inside LocaleBuilder::build().
        if !IsValidVariants(string::to_string_view(&raw const variants_stdstr)) {
            return Just_bool_148(false);
        }
        // c. Let variantSubtags be StringSplitToList(lowerVariants, "-").
        // d. For each element variant of variantSubtags, do
        // i. If variant cannot be matched by the unicode_variant_subtag Unicode
        // locale nonterminal, throw a RangeError exception.
        setVariant(builder, StringPiece::new_string_ref(&raw const variants_stdstr));
        rt::large!(built, Locale);
        build(built, builder, &raw mut status);
        let _built = rt::guard(built);
        if U_FAILURE(status) != 0 || Locale::isBogus(built) != 0 {
            return Just_bool_148(false);
        }
    }
    // 9. Set tag to CanonicalizeLanguageTag(tag).
    // 10.  If language is not undefined,
    // a. Assert: tag matches the unicode_language_id production.
    // b. Set tag to tag with the substring corresponding to the
    //    unicode_language_subtag production replaced by the string language.
    // 11. If script is not undefined, then
    // a. If tag does not contain a unicode_script_subtag production, then
    //   i. Set tag to the concatenation of the unicode_language_subtag
    //      production of tag, "-", script, and the rest of tag.
    // b. Else,
    //   i. Set tag to tag with the substring corresponding to the
    //      unicode_script_subtag production replaced by the string script.
    // 12. If region is not undefined, then
    // a. If tag does not contain a unicode_region_subtag production, then
    //   i. Set tag to the concatenation of the unicode_language_subtag
    //      production of tag, the substring corresponding to the  "-"
    //      unicode_script_subtag production if present, "-", region, and
    //      the rest of tag.
    // b. Else,
    // i. Set tag to tag with the substring corresponding to the
    //    unicode_region_subtag production replaced by the string region.
    // 13.  Return CanonicalizeLanguageTag(tag).
    Just_bool_148(true)
}

impl JSLocale {
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locale_str: DirectHandle_String_,
        options: DirectHandle_JSReceiver,
    ) -> MaybeDirectHandle_JSLocale {
        rt::large!(builder, LocaleBuilder);
        icu_78_ctor_00728(builder);
        let _builder = rt::guard(builder);
        let maybe_apply = ApplyOptionsToTag(isolate, locale_str, options, builder);
        if maybe_apply.IsEmpty() {
            return MaybeDirectHandle_JSLocale::new();
        }
        if !Maybe_bool::FromJust_const(&raw const maybe_apply) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kLocaleBadParameters)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSLocale::new_NullMaybeType(kNullMaybe);
        }
        let maybe_insert = InsertOptionsIntoLocale(isolate, options, builder);
        if maybe_insert.IsEmpty() {
            return MaybeDirectHandle_JSLocale::new();
        }
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(icu_locale, Locale);
        build(icu_locale, builder, &raw mut status);
        let _icu_locale = rt::guard(icu_locale);
        canonicalize(icu_locale, &raw mut status);
        if !Maybe_bool::FromJust_const(&raw const maybe_insert)
            || U_FAILURE(status) != 0
            || Locale::isBogus(icu_locale) != 0
        {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kLocaleBadParameters)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSLocale::new_NullMaybeType(kNullMaybe);
        }
        // 31. Set locale.[[Locale]] to r.[[locale]].
        let managed_locale = Managed_Locale::From(
            isolate,
            0,
            shared_ptr_Locale::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let locale = DirectHandle_JSLocale::new_JSLocale(Cast_JSLocale_JSObject_Handle(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_icu_locale(locale.op_arrow().op_arrow().op_arrow(), managed_locale.op_deref(), UPDATE_WRITE_BARRIER);
        MaybeDirectHandle_JSLocale::new_JSLocale(locale)
    }
}

pub unsafe fn Construct(isolate: *mut Isolate, icu_locale: *const Locale) -> MaybeDirectHandle_JSLocale {
    let managed_locale = Managed_Locale::From(
        isolate,
        0,
        shared_ptr_Locale::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
        allocation_type::kYoung,
    );
    let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
        Context::intl_locale_function(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(
        isolate,
        constructor,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
    )
    .To_Map_DirectHandle_Map_ptr(&raw mut map)
    {
        return MaybeDirectHandle_JSLocale::new_NullMaybeType(kNullMaybe);
    }
    let locale = DirectHandle_JSLocale::new_JSLocale(Cast_JSLocale_JSObject_Handle(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSLocale::set_icu_locale(locale.op_arrow().op_arrow().op_arrow(), managed_locale.op_deref(), UPDATE_WRITE_BARRIER);
    MaybeDirectHandle_JSLocale::new_JSLocale(locale)
}

impl JSLocale {
    pub unsafe fn Maximize(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSLocale {
        // ICU has limitation on the length of the locale while addLikelySubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::large!(source, Locale);
        icu_78_ctor_Locale_ref_4c688(
            source,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _source = rt::guard(source);
        rt::large!(result, Locale);
        createFromName(result, getBaseName(source));
        let _result = rt::guard(result);
        let mut status: UErrorCode = U_ZERO_ERROR;
        addLikelySubtags(result, &raw mut status);
        if rt::strlen(getBaseName(source)) != rt::strlen(getBaseName(result)) {
            // Base name is changed
            if rt::strlen(getBaseName(source)) != rt::strlen(icu_78_getName_const_1aa0f(source)) {
                // the source has extensions, get the extensions from the source.
                {
                    rt::large_temp!(t_2, LocaleBuilder);
                    rt::large_temp!(t_1, Locale);
                    build(
                        t_1.p(),
                        setVariant(
                            setScript(
                                setRegion(
                                    setLanguage(
                                        setLocale(
                                            {
                                                icu_78_ctor_00728(t_2.p());
                                                t_2.live()
                                            },
                                            source,
                                        ),
                                        {
                                            let mut v_3 = rt::room!(StringPiece);
                                            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_3, getLanguage(result));
                                            v_3
                                        },
                                    ),
                                    {
                                        let mut v_4 = rt::room!(StringPiece);
                                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_4, getCountry(result));
                                        v_4
                                    },
                                ),
                                {
                                    let mut v_5 = rt::room!(StringPiece);
                                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_5, getScript(result));
                                    v_5
                                },
                            ),
                            {
                                let mut v_6 = rt::room!(StringPiece);
                                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_6, getVariant(result));
                                v_6
                            },
                        ),
                        &raw mut status,
                    );
                    icu_78_op_assign_Locale_ref_b9a73(result, t_1.live())
                };
            }
        } else {
            // Base name is not changed
            icu_78_op_assign_Locale_ref_38e3d(result, source);
        }
        if U_FAILURE(status) != 0 || Locale::isBogus(result) != 0 {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kLocaleBadParameters)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSLocale::new_NullMaybeType(kNullMaybe);
        }
        Construct(isolate, result)
    }

    pub unsafe fn Minimize(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSLocale {
        // ICU has limitation on the length of the locale while minimizeSubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::large!(source, Locale);
        icu_78_ctor_Locale_ref_4c688(
            source,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _source = rt::guard(source);
        rt::large!(result, Locale);
        createFromName(result, getBaseName(source));
        let _result = rt::guard(result);
        let mut status: UErrorCode = U_ZERO_ERROR;
        minimizeSubtags(result, &raw mut status);
        if strcmp(getBaseName(source), getBaseName(result)) != 0 {
            // Base name is changed
            if rt::strlen(getBaseName(source)) != rt::strlen(icu_78_getName_const_1aa0f(source)) {
                // the source has extensions, get the extensions from the source.
                {
                    rt::large_temp!(t_2, LocaleBuilder);
                    rt::large_temp!(t_1, Locale);
                    build(
                        t_1.p(),
                        setVariant(
                            setScript(
                                setRegion(
                                    setLanguage(
                                        setLocale(
                                            {
                                                icu_78_ctor_00728(t_2.p());
                                                t_2.live()
                                            },
                                            source,
                                        ),
                                        {
                                            let mut v_3 = rt::room!(StringPiece);
                                            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_3, getLanguage(result));
                                            v_3
                                        },
                                    ),
                                    {
                                        let mut v_4 = rt::room!(StringPiece);
                                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_4, getCountry(result));
                                        v_4
                                    },
                                ),
                                {
                                    let mut v_5 = rt::room!(StringPiece);
                                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_5, getScript(result));
                                    v_5
                                },
                            ),
                            {
                                let mut v_6 = rt::room!(StringPiece);
                                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_6, getVariant(result));
                                v_6
                            },
                        ),
                        &raw mut status,
                    );
                    icu_78_op_assign_Locale_ref_b9a73(result, t_1.live())
                };
            }
        } else {
            // Base name is not changed
            icu_78_op_assign_Locale_ref_38e3d(result, source);
        }
        if U_FAILURE(status) != 0 || Locale::isBogus(result) != 0 {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kLocaleBadParameters)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSLocale::new_NullMaybeType(kNullMaybe);
        }
        Construct(isolate, result)
    }
}

pub unsafe fn GetKeywordValuesFromLocale_Calendar(
    isolate: *mut Isolate,
    key: *const i8,
    unicode_key: *const i8,
    locale: *const Locale,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut ext = rt::room!(string);
    Locale::getUnicodeKeywordValue_string(
        &raw mut ext,
        locale,
        {
            let mut v_1 = rt::room!(StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, unicode_key);
            v_1
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !string::empty(&raw const ext) {
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            string::c_str(&raw const ext),
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        return MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
    }
    status = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_65b6(
        icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_3051f(
            key,
            locale,
            commonly_used as i8,
            &raw mut status,
        ),
    );
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::large_temp!(t_2, __Cr_function_fn_2cd9a);
        rt::large_temp!(t_3, __Cr_function_fn_42813);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_67fb3(
            t_2.p(),
            GetKeywordValuesFromLocale_Calendar_Lambda { unicode_key },
        );
        Intl::ToJSArray(
            isolate,
            t_2.live(),
            enumeration.get(),
            {
                __Cr_function_fn_42813::ctor_fn_void(t_3.p(), removes);
                t_3.live()
            },
            sort,
        )
    }
}

pub unsafe fn GetKeywordValuesFromLocale_Collator(
    isolate: *mut Isolate,
    key: *const i8,
    unicode_key: *const i8,
    locale: *const Locale,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut ext = rt::room!(string);
    Locale::getUnicodeKeywordValue_string(
        &raw mut ext,
        locale,
        {
            let mut v_1 = rt::room!(StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, unicode_key);
            v_1
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !string::empty(&raw const ext) {
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            string::c_str(&raw const ext),
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        return MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
    }
    status = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_65b6(
        icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3(
            key,
            locale,
            commonly_used as i8,
            &raw mut status,
        ),
    );
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::large_temp!(t_2, __Cr_function_fn_2cd9a);
        rt::large_temp!(t_3, __Cr_function_fn_42813);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_af6ea(
            t_2.p(),
            GetKeywordValuesFromLocale_Collator_Lambda { unicode_key },
        );
        Intl::ToJSArray(
            isolate,
            t_2.live(),
            enumeration.get(),
            {
                __Cr_function_fn_42813::ctor_fn_void(t_3.p(), removes);
                t_3.live()
            },
            sort,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeywordValuesFromLocale_Collator_Lambda {
    pub unicode_key: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeywordValuesFromLocale_Calendar_Lambda {
    pub unicode_key: *const i8,
}

impl GetKeywordValuesFromLocale_Collator_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, value: *const i8) {
        string::ctor_0(ret, uloc_toUnicodeLocaleType_78((*this).unicode_key, value), rt::zeroed!(allocator_i8));
    }
}

impl GetKeywordValuesFromLocale_Calendar_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, value: *const i8) {
        string::ctor_0(ret, uloc_toUnicodeLocaleType_78((*this).unicode_key, value), rt::zeroed!(allocator_i8));
    }
}

// https://tc39.es/ecma402/#sec-canonicalunicodesubdivision
pub unsafe fn CanonicalUnicodeSubdivision(ret: *mut string, icu_locale: *const Locale, key: *const i8) {
    let mut status: UErrorCode = U_ZERO_ERROR;
    // 1. Let subdivision be UnicodeExtensionValue(locale, key).
    let mut subdivision = rt::room!(string);
    Locale::getUnicodeKeywordValue_string(
        &raw mut subdivision,
        icu_locale,
        {
            let mut v_1 = rt::room!(StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, key);
            v_1
        },
        &raw mut status,
    );
    let _subdivision = rt::guard(&raw mut subdivision);
    // 2. If subdivision is ~empty~, return undefined.
    if U_FAILURE(status) != 0 || string::empty(&raw const subdivision) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    // 3. If subdivision cannot be matched by the unicode_subdivision_id Unicode
    // locale nonterminal, return undefined.
    // unicode_subdivision_id = unicode_region_subtag unicode_subdivision_suffix
    // unicode_region_subtag = (alpha{2} | digit{3})
    // unicode_subdivision_suffix = alphanum{1,4}
    //
    // 4. Let region be the longest prefix of subdivision matched by the
    // unicode_region_subtag Unicode locale nonterminal.
    // Real examples: "gbeng" -> region "GB", "usca" -> region "US", "001abc" ->
    // region "001".
    let sub_view = string::to_string_view(&raw const subdivision);
    let mut region = string_view::__Cr_new_41bb1();
    if sub_view.length() >= 4 && IsDigit(sub_view.__Cr_substr_usize_usize_const_620df(0, 3), 3, 3) {
        if !IsAlphanum(sub_view.__Cr_substr_usize_usize_const_620df(3, usize::MAX), 1, 4) {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        region = sub_view.__Cr_substr_usize_usize_const_620df(0, 3);
    } else {
        if sub_view.length() < 3
            || !IsAlpha(sub_view.__Cr_substr_usize_usize_const_620df(0, 2), 2, 2)
            || !IsAlphanum(sub_view.__Cr_substr_usize_usize_const_620df(2, usize::MAX), 1, 4)
        {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        region = sub_view.__Cr_substr_usize_usize_const_620df(0, 2);
    }
    // 5. Let regionLocale be the string-concatenation of "und-" and region.
    // 6. Set regionLocale to CanonicalizeUnicodeLocaleId(regionLocale).
    // 7. Return GetLocaleRegion(regionLocale).
    string::ctor_string_view_0(ret, region, rt::zeroed!(allocator_i8));
    let _result = rt::guard(ret);
    transform_1ff2(
        string::begin(ret),
        string::end(ret),
        string::begin(ret),
        CanonicalUnicodeSubdivision_Lambda { _empty: 0 },
    );
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalUnicodeSubdivision_Lambda {
    pub _empty: u8,
}

impl CanonicalUnicodeSubdivision_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i32 { toupper(c as i32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionPreferenceRecord {
    pub region: string,
    pub region_override: string,
}

impl rt::Destroy for RegionPreferenceRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionPreferenceRecord) { RegionPreferenceRecord::dtor(this) }
}

impl RegionPreferenceRecord {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).region_override);
        string::dtor(&raw mut (*this).region);
    }
}

// https://tc39.es/ecma402/#sec-regionpreference
pub unsafe fn RegionPreference(ret: *mut RegionPreferenceRecord, icu_locale: *const Locale) {
    // 1. Let region be GetLocaleRegion(locale).
    let country = getCountry(icu_locale);
    let mut region = rt::room!(string);
    string::ctor_0(
        &raw mut region,
        if !country.is_null() { country } else { rt::EMPTY.as_ptr() },
        rt::zeroed!(allocator_i8),
    );
    let _region = rt::guard(&raw mut region);
    // 2. If region is undefined, then
    if string::empty(&raw const region) {
        // a. Set region to CanonicalUnicodeSubdivision(locale, "sd").
        {
            rt::temp!(t_1, string);
            CanonicalUnicodeSubdivision(t_1.p(), icu_locale, c"sd".as_ptr());
            string::__Cr_op_assign_string_ref_7549b(&raw mut region, t_1.live())
        };
        // b. If region is undefined, then
        if string::empty(&raw const region) {
            // i. Let maximal be the result of the Add Likely Subtags algorithm
            // applied to locale. If an error is signaled, set maximal to locale.
            // ii. Set maximal to CanonicalizeUnicodeLocaleId(maximal).
            let mut status: UErrorCode = U_ZERO_ERROR;
            rt::large!(maximal, Locale);
            icu_78_ctor_Locale_ref_4c688(maximal, icu_locale);
            let _maximal = rt::guard(maximal);
            addLikelySubtags(maximal, &raw mut status);
            if U_FAILURE(status) != 0 {
                icu_78_op_assign_Locale_ref_38e3d(maximal, icu_locale);
            }
            // iii. Set region to GetLocaleRegion(maximal).
            let max_country = getCountry(maximal);
            string::op_assign_i8_ptr(
                &raw mut region,
                if !max_country.is_null() { max_country } else { rt::EMPTY.as_ptr() },
            );
            // iv. If region is undefined, then
            if string::empty(&raw const region) {
                // 1. Set region to "001".
                string::op_assign_i8_ptr(&raw mut region, c"001".as_ptr());
            }
        }
    }
    // 3. Let regionOverride be CanonicalUnicodeSubdivision(locale, "rg").
    let mut region_override = rt::room!(string);
    CanonicalUnicodeSubdivision(&raw mut region_override, icu_locale, c"rg".as_ptr());
    let _region_override = rt::guard(&raw mut region_override);
    // 4. Return { [[Region]]: region, [[RegionOverride]]: regionOverride }.
    string::__Cr_ctor_string_ref_366d5(&raw mut (*ret).region, &raw const region);
    string::__Cr_ctor_string_ref_366d5(&raw mut (*ret).region_override, &raw const region_override);
}

// Applies RegionPreference(icu_locale) to construct an icu::Locale with the
// preferred lookup region. Implements region resolution for:
// - (CalendarsOfLocale) 2-3. Let preference be
// RegionPreference(loc.[[Locale]]).
//   If preference.[[RegionOverride]] is not undefined, let preferredRegions be
//   « preference.[[RegionOverride]], preference.[[Region]] »; else ...
// - (HourCyclesOfLocale) 2-3. Let preference be
// RegionPreference(loc.[[Locale]]).
//   If preference.[[RegionOverride]] is not undefined, let preferredRegions be
//   « preference.[[RegionOverride]], preference.[[Region]] »; else ...
// - (WeekInfoOfLocale) 1-5. Let preference be RegionPreference(loc.[[Locale]]).
//   Select lookupRegion based on regionOverride or region.
pub unsafe fn ApplyRegionPreference(ret: *mut Locale, icu_locale: *const Locale) {
    let mut pref = rt::room!(RegionPreferenceRecord);
    RegionPreference(&raw mut pref, icu_locale);
    let _pref = rt::guard(&raw mut pref);
    let mut lookup_region = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(
        &raw mut lookup_region,
        if !string::empty(&raw const pref.region_override) {
            &raw mut pref.region_override
        } else {
            &raw mut pref.region
        },
    );
    let _lookup_region = rt::guard(&raw mut lookup_region);
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(res, Locale);
    {
        rt::large_temp!(t_1, LocaleBuilder);
        icu_78_ctor_00728(t_1.p());
        build(
            res,
            setRegion(setLocale(t_1.live(), icu_locale), StringPiece::new_string_ref(&raw const lookup_region)),
            &raw mut status,
        );
    }
    let _res = rt::guard(res);
    icu_78_ctor_Locale_ref_4c688(ret, if U_SUCCESS(status) != 0 { res } else { icu_locale });
}

pub unsafe fn CalendarsForLocale(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle_JSArray {
    GetKeywordValuesFromLocale_Calendar(
        isolate,
        c"calendar".as_ptr(),
        c"ca".as_ptr(),
        icu_locale,
        None,
        commonly_used,
        sort,
    )
}

impl JSLocale {
    pub unsafe fn GetCalendars(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSArray {
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        {
            rt::large_temp!(t_1, Locale);
            ApplyRegionPreference(t_1.p(), icu_locale);
            CalendarsForLocale(isolate, t_1.live(), true, false)
        }
    }
}

impl Intl {
    pub unsafe fn AvailableCalendars(isolate: *mut Isolate) -> MaybeDirectHandle_JSArray {
        rt::large!(icu_locale, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            icu_locale,
            c"und".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        let _icu_locale = rt::guard(icu_locale);
        CalendarsForLocale(isolate, icu_locale, false, true)
    }
}

impl JSLocale {
    pub unsafe fn GetCollations(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSArray {
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        GetKeywordValuesFromLocale_Collator(
            isolate,
            c"collations".as_ptr(),
            c"co".as_ptr(),
            icu_locale,
            Some(Intl::RemoveCollation),
            true,
            true,
        )
    }

    pub unsafe fn GetHourCycles(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSArray {
        // Let preferred be loc.[[HourCycle]].
        // Let locale be loc.[[Locale]].
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        let factory = Isolate::factory(isolate);
        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut ext = rt::room!(string);
        Locale::getUnicodeKeywordValue_string(
            &raw mut ext,
            icu_locale,
            {
                let mut v_1 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, c"hc".as_ptr());
                v_1
            },
            &raw mut status,
        );
        let _ext = rt::guard(&raw mut ext);
        if !string::empty(&raw const ext) {
            let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                factory as *mut FactoryBase_Factory,
                string::c_str(&raw const ext),
                allocation_type::kYoung,
            ));
            TaggedArrayBase_FixedArray_Object::set(
                fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            return MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
                factory,
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
        }
        status = U_ZERO_ERROR;
        let mut generator: unique_ptr_DateTimePatternGenerator = {
            rt::large_temp!(t_2, Locale);
            ApplyRegionPreference(t_2.p(), icu_locale);
            unique_ptr_DateTimePatternGenerator::new_f872(icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(
                t_2.live(),
                &raw mut status,
            ))
        };
        let _generator = rt::guard(&raw mut generator);
        if U_FAILURE(status) != 0 {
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
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        let hc = getDefaultHourCycle(generator.op_arrow(), &raw mut status);
        if U_FAILURE(status) != 0 {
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
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        let mut hour_cycle = DirectHandle_String_::new();
        match hc {
            UDAT_HOUR_CYCLE_11 => {
                hour_cycle = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::h11_string(
                    factory as *mut FactoryBase_Factory,
                ));
            }
            UDAT_HOUR_CYCLE_12 => {
                hour_cycle = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::h12_string(
                    factory as *mut FactoryBase_Factory,
                ));
            }
            UDAT_HOUR_CYCLE_23 => {
                hour_cycle = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::h23_string(
                    factory as *mut FactoryBase_Factory,
                ));
            }
            UDAT_HOUR_CYCLE_24 => {
                hour_cycle = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::h24_string(
                    factory as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        TaggedArrayBase_FixedArray_Object::set(
            fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(hour_cycle.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn GetNumberingSystems(
        isolate: *mut Isolate,
        locale: DirectHandle_JSLocale,
    ) -> MaybeDirectHandle_JSArray {
        // Let locale be loc.[[Locale]].
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        let factory = Isolate::factory(isolate);
        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let mut status: UErrorCode = U_ZERO_ERROR;
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut numbering_system = rt::room!(string);
        Locale::getUnicodeKeywordValue_string(
            &raw mut numbering_system,
            icu_locale,
            {
                let mut v_1 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, c"nu".as_ptr());
                v_1
            },
            &raw mut status,
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        if string::empty(&raw const numbering_system) {
            {
                rt::temp!(t_2, string);
                Intl::GetNumberingSystem(t_2.p(), icu_locale);
                string::__Cr_op_assign_string_ref_7549b(&raw mut numbering_system, t_2.live())
            };
        }
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            string::c_str(&raw const numbering_system),
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn GetTimeZones(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_Object {
        // Let locale be loc.[[Locale]].
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Locale_Ptr::op_deref(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        let factory = Isolate::factory(isolate);
        // If the unicode_language_id production of locale does not contain the
        // ["-" unicode_region_subtag] sequence, return undefined.
        let region = getCountry(icu_locale);
        if region.is_null() || rt::strlen(region) == 0 {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            ));
        }
        // Let list be a List of 1 or more time zone identifiers, which must be String
        // values indicating a Zone or Link name of the IANA Time Zone Database,
        // sorted in descending preference of those in common use in region.
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut enumeration = unique_ptr_StringEnumeration::new_65b6(createTimeZoneIDEnumeration(
            UCAL_ZONE_TYPE_CANONICAL,
            region,
            std::ptr::null::<i32>(),
            &raw mut status,
        ));
        let _enumeration = rt::guard(&raw mut enumeration);
        if U_FAILURE(status) != 0 {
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
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_JSArray_MaybeDirectHandle_JSArray(Intl::ToJSArray(
            isolate,
            &mut rt::scoped(__Cr_function_fn_2cd9a::new(std::ptr::null_mut::<rt::c_void>())).0,
            enumeration.get(),
            &mut rt::scoped(__Cr_function_fn_42813::new(std::ptr::null_mut::<rt::c_void>())).0,
            true,
        ))
    }

    pub unsafe fn GetTextInfo(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Let dir be "ltr".
        let dir: DirectHandle_String_ = {
            rt::temp!(t_1, Managed_Locale_Ptr);
            *t_1.p() = Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
            DirectHandle_String_::new_InternalizedString(
                if isRightToLeft(Managed_Locale_Ptr::op_arrow(t_1.live())) != 0 {
                    FactoryBase_Factory::rtl_string(factory as *mut FactoryBase_Factory)
                } else {
                    FactoryBase_Factory::ltr_string(factory as *mut FactoryBase_Factory)
                },
            )
        };
        rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(info), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::direction_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(dir), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, info, factory->direction_string(), dir, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(info)
    }

    pub unsafe fn GetWeekInfo(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> MaybeDirectHandle_JSObject {
        // Assert: locale matches the unicode_locale_id production.
        let factory = Isolate::factory(isolate);
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut calendar: unique_ptr_Calendar = {
            rt::temp!(t_2, Managed_Locale_Ptr);
            rt::large_temp!(t_1, Locale);
            ApplyRegionPreference(
                t_1.p(),
                Managed_Locale_Ptr::op_deref({
                    *t_2.p() =
                        Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
                    t_2.live()
                }),
            );
            unique_ptr_Calendar::new_default_delete_Calendar_0_Calendar_ptr(
                icu_78_createInstance_Locale_ref_UErrorCode_ref_4e055(t_1.live(), &raw mut status),
            )
        };
        let _calendar = rt::guard(&raw mut calendar);
        if U_FAILURE(status) != 0 {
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
            return MaybeDirectHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        // Let fd be the weekday value indicating which day of the week is considered
        // the 'first' day, for calendar purposes, in the locale.
        let fd = weekdayFromEDaysOfWeek(getFirstDayOfWeek(calendar.op_arrow()));
        // Let wi be ! WeekInfoOfLocale(loc).
        // Let we be ! CreateArrayFromList( wi.[[Weekend]] ).
        let mut wi = Cast_FixedArray_FixedArray_Handle(
            FactoryBase_Factory::NewFixedArray(
                factory as *mut FactoryBase_Factory,
                2,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut length: i32 = 0;
        let mut i: i32 = 1;
        while i <= 7 {
            let day: UCalendarDaysOfWeek = if i == 7 { UCAL_SUNDAY } else { i.wrapping_add(1) as UCalendarDaysOfWeek };
            let this_3 = calendar.op_arrow() as *const Calendar;
            if UCAL_WEEKDAY as i32
                != ((**(this_3 as *const *const Calendar_vtable)).getDayOfWeekType)(this_3, day, &raw mut status) as i32
            {
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    wi.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    length as u32,
                    Smi::FromInt(i),
                );
                length = length.wrapping_add(1);
                let _cmp = CmpLEImpl_i32_i32(length, 2);
                rt::check!(_cmp, V8_Fatal, c"length <= 2");
            }
            i = i.wrapping_add(1);
        }
        if length != 2 {
            wi = FixedArray::RightTrimOrEmpty_Handle(isolate, wi, length as u32);
        }
        let we = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray(wi),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        if U_FAILURE(status) != 0 {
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
            return MaybeDirectHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(info), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::firstDay_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, fd)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, info, factory->firstDay_string(), factory->NewNumberFromInt(fd), Just(kDontThrow)) .FromJust()");
        rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(info), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::weekend_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_JSArray_DirectHandle_JSArray(we), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, info, factory->weekend_string(), we, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(info)
    }

    pub unsafe fn Language(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let mut language = getLanguage(Managed_Locale_Ptr::op_arrow(&raw mut icu_locale));
        if rt::strlen(language) == 0 {
            language = JSLocale_Language_kUnd.p() as *const i8;
        }
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            language,
            allocation_type::kYoung,
        ))
    }
}

pub static JSLocale_Language_kUnd: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"und"));

impl JSLocale {
    pub unsafe fn Script(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let script = getScript(Managed_Locale_Ptr::op_arrow(&raw mut icu_locale));
        if rt::strlen(script) == 0 {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            ));
        }
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            script,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn Variants(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        let factory = Isolate::factory(isolate);
        let mut variants = rt::room!(string);
        string::ctor_0(
            &raw mut variants,
            getVariant(Managed_Locale_Ptr::op_arrow(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            )),
            rt::zeroed!(allocator_i8),
        );
        let _variants = rt::guard(&raw mut variants);
        if string::length(&raw const variants) == 0 {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            ));
        }
        // icu::Locale::getVariants() return the variants in upper case characters
        // with '_', we need to convert it to lower case and '-' before return.
        transform_728d(
            string::begin(&raw mut variants),
            string::end(&raw mut variants),
            string::begin(&raw mut variants),
            JSLocale_Variants_Lambda { _empty: 0 },
        );
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            string::c_str(&raw const variants),
            allocation_type::kYoung,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLocale_Variants_Lambda {
    pub _empty: u8,
}

impl JSLocale_Variants_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i8 {
        if c == b'_' {
            return b'-' as i8;
        }
        tolower(c as i32) as i8
    }
}

impl JSLocale {
    pub unsafe fn Region(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let region = getCountry(Managed_Locale_Ptr::op_arrow(&raw mut icu_locale));
        if rt::strlen(region) == 0 {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                factory as *mut FactoryBase_Factory,
            ));
        }
        DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            region,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn BaseName(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_String_ {
        rt::large!(icu_locale, Locale);
        createFromName(
            icu_locale,
            getBaseName(Managed_Locale_Ptr::op_arrow(
                &mut rt::scoped(Managed_Locale::ptr(
                    Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            )),
        );
        let _icu_locale = rt::guard(icu_locale);
        let mut base_name = rt::room!(string);
        {
            rt::temp!(t_1, Maybe_string);
            Intl::ToLanguageTag(t_1.p(), icu_locale);
            Maybe_string::FromJust(&raw mut base_name, t_1.live());
        }
        let _base_name = rt::guard(&raw mut base_name);
        DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const base_name),
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn Calendar(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        UnicodeKeywordValue(isolate, locale, c"ca".as_ptr())
    }

    pub unsafe fn CaseFirst(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        UnicodeKeywordValue(isolate, locale, c"kf".as_ptr())
    }

    pub unsafe fn Collation(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        UnicodeKeywordValue(isolate, locale, c"co".as_ptr())
    }

    pub unsafe fn FirstDayOfWeek(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        UnicodeKeywordValue(isolate, locale, c"fw".as_ptr())
    }

    pub unsafe fn HourCycle(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        UnicodeKeywordValue(isolate, locale, c"hc".as_ptr())
    }

    pub unsafe fn Numeric(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut numeric = rt::room!(string);
        Locale::getUnicodeKeywordValue_string(
            &raw mut numeric,
            Managed_Locale_Ptr::op_arrow(&raw mut icu_locale),
            {
                let mut v_1 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, c"kn".as_ptr());
                v_1
            },
            &raw mut status,
        );
        let _numeric = rt::guard(&raw mut numeric);
        DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            factory as *mut FactoryBase_Factory,
            op_eq_i8_char_traits_i8_allocator_i8(&raw const numeric, c"true".as_ptr()),
        ))
    }

    pub unsafe fn NumberingSystem(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_Object {
        UnicodeKeywordValue(isolate, locale, c"nu".as_ptr())
    }

    pub unsafe fn ToString(ret: *mut string, locale: DirectHandle_JSLocale) {
        let mut icu_locale = Managed_Locale::ptr(Self::icu_locale(locale.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_locale = rt::guard(&raw mut icu_locale);
        {
            rt::temp!(t_1, Maybe_string);
            Intl::ToLanguageTag(t_1.p(), Managed_Locale_Ptr::op_deref(&raw mut icu_locale));
            Maybe_string::FromJust(ret, t_1.live());
        }
    }

    pub unsafe fn ToString_Isolate_ptr(isolate: *mut Isolate, locale: DirectHandle_JSLocale) -> DirectHandle_String_ {
        let mut locale_str = rt::room!(string);
        Self::ToString(&raw mut locale_str, locale);
        let _locale_str = rt::guard(&raw mut locale_str);
        DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const locale_str),
            allocation_type::kYoung,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLocale {
    pub base: JSObject,
    pub icu_locale_: TaggedMember_Foreign,
}

impl JSLocale {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
