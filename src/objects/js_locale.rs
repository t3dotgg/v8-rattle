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
use crate::include::v8_internal::kIcuLocaleTag;
use crate::include::v8_maybe::{Maybe, Maybe_string_view, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_8eaa9, __Cr_function_fn_2cd9a};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator, unique_ptr_StringEnumeration,
};
use crate::lib::__optional::optional::optional_string_view;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string_view;
use crate::lib::array::{__Cr_array_b7f31, array_string_view_3, array_string_view_4};
use crate::lib::ctype::{tolower, toupper};
use crate::lib::set::set_string;
use crate::lib::span::{span_const_string_view, span_string_view};
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    U_FAILURE, U_ILLEGAL_ARGUMENT_ERROR, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, Calendar_EDaysOfWeek, Calendar_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_SUNDAY, UCAL_WEEKDAY, UCAL_ZONE_TYPE_CANONICAL, UCalendarDaysOfWeek,
};
use crate::lib::third_party::icu::source::i18n::unicode::udat::{
    UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24,
};
use crate::src::base::bounds::{IsInRange_usize_usize, base_IsInRange_T_T_T_20_32219};
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{AllocationHint, ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__algorithm::transform::{transform_1ff2, transform_728d, transform_813c};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::option_utils::{GetBoolOption, GetStringOption, GetStringOption_string_view};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::internal_Union_e13b5;

impl JSLocale {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn icu_locale(this: *const Self) -> internal_Tagged_c3d49<Managed<Locale>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<Locale>>(
            (*this).icu_locale_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_locale(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<Locale>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_locale_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<Locale>>(value),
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

/// Inserts tags from options into locale string.
pub unsafe fn InsertOptionsIntoLocale(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    builder: *mut LocaleBuilder,
) -> Maybe<bool> {
    let empty_values = span_string_view::__Cr_new_eeca1();
    let kOptionToUnicodeTagMap = __Cr_array_b7f31::<OptionData, 7> {
        __elems_: [
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_calendar_string_5021e
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"ca".as_ptr(),
                possible_values: span_const_string_view::__Cr_new_T_468_fc02b(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_collation_string_98683
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"co".as_ptr(),
                possible_values: span_const_string_view::__Cr_new_T_468_fc02b(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_firstDayOfWeek_string_8aacc
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"fw".as_ptr(),
                possible_values: span_const_string_view::__Cr_new_T_468_fc02b(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_hourCycle_string_56e31
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"hc".as_ptr(),
                possible_values: span_const_string_view::new_T_461::<4>(InsertOptionsIntoLocale_hour_cycle_values.p()),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_caseFirst_string_6d28e
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"kf".as_ptr(),
                possible_values: span_const_string_view::new_T_461::<3>(InsertOptionsIntoLocale_case_first_values.p()),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_numeric_string_fa658
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"kn".as_ptr(),
                possible_values: span_const_string_view::__Cr_new_T_468_fc02b(empty_values),
                is_bool_value: true,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"nu".as_ptr(),
                possible_values: span_const_string_view::__Cr_new_T_468_fc02b(empty_values),
                is_bool_value: false,
            },
        ],
    };
    // TODO(cira): Pass in values as per the spec to make this to be
    // spec compliant.

    for option_to_bcp47 in rt::each(
        __Cr_array_b7f31::<OptionData, 7>::begin_const(&raw const kOptionToUnicodeTagMap).__i_,
        __Cr_array_b7f31::<OptionData, 7>::end_const(&raw const kOptionToUnicodeTagMap).__i_,
    ) {
        let mut value_bool = false;
        let this_1 = Isolate::factory(isolate);
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>((*option_to_bcp47)
            .object_key
            .get::<unsafe fn(*mut Factory) -> Handle<InternalizedString>, _>(this_1)(
            (*option_to_bcp47).object_key.adjust(this_1),
        ));
        let mut found = false;
        let mut value_str = basic_string_view::<i8, char_traits_i8>::new();
        rt::local!(owned, basic_string<i8>);
        <basic_string<i8>>::ctor(owned);
        let _owned = rt::guard(owned);
        if (*option_to_bcp47).is_bool_value {
            if !Maybe::<bool>::v8_To_T_const_78c1d(
                &GetBoolOption(isolate, options, name, c"locale".as_ptr(), &raw mut value_bool),
                &raw mut found,
            ) {
                return Maybe::<bool>::v8_new_0d463();
            }
        } else if (*option_to_bcp47).possible_values.empty() {
            // We just wish to fetch the string
            let mut output = DirectHandle::<String_>::new();
            if !Maybe::<bool>::v8_To_T_const_78c1d(
                &GetStringOption(isolate, options, name, c"locale".as_ptr(), &raw mut output),
                &raw mut found,
            ) {
                return Maybe::<bool>::v8_new_0d463();
            }
            if found {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    String_::ToStdString(t_2.p(), output.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(owned, t_2.live());
                }
                value_str = <basic_string<i8>>::to_string_view(owned);
            }
        } else {
            // The string is expected to be in a particular set.
            if !Maybe_string_view::v8_To_T_const_14235(
                &GetStringOption_string_view(
                    isolate,
                    options,
                    name,
                    c"locale".as_ptr(),
                    (*option_to_bcp47).possible_values,
                    (*option_to_bcp47).possible_values,
                    optional_string_view::__Cr_new_T_389_124fd(basic_string_view::<i8, char_traits_i8>::new()),
                ),
                &raw mut value_str,
            ) {
                return Maybe::<bool>::v8_new_0d463();
            }
            if !value_str.empty() {
                found = true;
            }
        }
        // TODO(cira): Use fallback value if value is not found to make
        // this spec compliant.
        if !found {
            continue;
        }
        let mut type_ = value_str.data();
        if strcmp((*option_to_bcp47).key, c"fw".as_ptr()) == 0 {
            for value_to_type in rt::each(
                __Cr_array_b7f31::<ValueAndType, 8>::begin_const(InsertOptionsIntoLocale_kFirstDayValuesAndTypes.p())
                    .__i_,
                __Cr_array_b7f31::<ValueAndType, 8>::end_const(InsertOptionsIntoLocale_kFirstDayValuesAndTypes.p())
                    .__i_,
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
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
        setUnicodeLocaleKeyword(
            builder,
            {
                rt::local!(v_3, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_3, (*option_to_bcp47).key);
                *v_3
            },
            {
                rt::local!(v_4, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_4, type_);
                *v_4
            },
        );
    }
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub static InsertOptionsIntoLocale_hour_cycle_values: rt::Const<array_string_view_4> =
    rt::Const::new(array_string_view_4 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h11".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h12".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h23".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"h24".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ],
    });

pub static InsertOptionsIntoLocale_case_first_values: rt::Const<array_string_view_3> =
    rt::Const::new(array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"upper".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"lower".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"false".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ],
    });

pub static InsertOptionsIntoLocale_kFirstDayValuesAndTypes: rt::Const<__Cr_array_b7f31<ValueAndType, 8>> =
    rt::Const::new(__Cr_array_b7f31::<ValueAndType, 8> {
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
    locale: DirectHandle<JSLocale>,
    key: *const i8,
) -> DirectHandle<Object> {
    let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
        JSLocale::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    );
    let _icu_locale = rt::guard(&raw mut icu_locale);
    let mut status = U_ZERO_ERROR;
    let mut value = rt::room!(basic_string<i8>);
    Locale::getUnicodeKeywordValue_string(
        &raw mut value,
        Managed_Ptr::<Locale>::op_arrow(&raw mut icu_locale),
        {
            rt::local!(v_1, StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(v_1, key);
            *v_1
        },
        &raw mut status,
    );
    let _value = rt::guard(&raw mut value);
    if status == U_ILLEGAL_ARGUMENT_ERROR || <basic_string<i8>>::__Cr_empty_const_672c8(&raw const value) {
        return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const value, c"yes".as_ptr()) {
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut value, c"true".as_ptr());
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const value, c"true".as_ptr()) && strcmp(key, c"kf".as_ptr()) == 0 {
        return DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewStringFromStaticChars::<1>(
            Isolate::factory(isolate),
            rt::EMPTY.as_ptr() as *const [i8; 1],
            allocation_type::kYoung,
        ));
    }
    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const value),
            allocation_type::kYoung,
        ),
    )
}

pub unsafe fn IsCheckRange(
    str_: basic_string_view<i8, char_traits_i8>,
    min: usize,
    max: usize,
    range_check_func: Option<unsafe fn(i8) -> bool>,
) -> bool {
    if !IsInRange_usize_usize(str_.length(), min, max) {
        return false;
    }
    for i in 0..str_.length() {
        if !rt::known(range_check_func)(*str_.op_index(i)) {
            return false;
        }
    }
    true
}

pub unsafe fn IsAlpha(str_: basic_string_view<i8, char_traits_i8>, min: usize, max: usize) -> bool {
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
        base_IsInRange_T_T_T_20_32219(c, b'a' as i8, b'z' as i8)
            || base_IsInRange_T_T_T_20_32219(c, b'A' as i8, b'Z' as i8)
    }
}

pub unsafe fn IsDigit(str_: basic_string_view<i8, char_traits_i8>, min: usize, max: usize) -> bool {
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
    pub unsafe fn call(this: *const Self, c: i8) -> bool { base_IsInRange_T_T_T_20_32219(c, b'0' as i8, b'9' as i8) }
}

pub unsafe fn IsAlphanum(str_: basic_string_view<i8, char_traits_i8>, min: usize, max: usize) -> bool {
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
        base_IsInRange_T_T_T_20_32219(c, b'a' as i8, b'z' as i8)
            || base_IsInRange_T_T_T_20_32219(c, b'A' as i8, b'Z' as i8)
            || base_IsInRange_T_T_T_20_32219(c, b'0' as i8, b'9' as i8)
    }
}

pub unsafe fn IsUnicodeLanguageSubtag(value: basic_string_view<i8, char_traits_i8>) -> bool {
    // unicode_language_subtag = alpha{2,3} | alpha{5,8};
    IsAlpha(value, 2, 3) || IsAlpha(value, 5, 8)
}

pub unsafe fn IsUnicodeScriptSubtag(value: basic_string_view<i8, char_traits_i8>) -> bool {
    // unicode_script_subtag = alpha{4} ;
    IsAlpha(value, 4, 4)
}

pub unsafe fn IsUnicodeRegionSubtag(value: basic_string_view<i8, char_traits_i8>) -> bool {
    // unicode_region_subtag = (alpha{2} | digit{3});
    IsAlpha(value, 2, 2) || IsDigit(value, 3, 3)
}

pub unsafe fn IsDigitAlphanum3(value: basic_string_view<i8, char_traits_i8>) -> bool {
    value.length() == 4
        && base_IsInRange_T_T_T_20_32219(*value.op_index(0), b'0' as i8, b'9' as i8)
        && IsAlphanum(value.__Cr_substr_usize_usize_const_620df(1, usize::MAX), 3, 3)
}

pub unsafe fn IsUnicodeVariantSubtag(value: basic_string_view<i8, char_traits_i8>) -> bool {
    // unicode_variant_subtag = (alphanum{5,8} | digit alphanum{3}) ;
    IsAlphanum(value, 5, 8) || IsDigitAlphanum3(value)
}

pub unsafe fn IsExtensionSingleton(value: basic_string_view<i8, char_traits_i8>) -> bool { IsAlphanum(value, 1, 1) }

pub unsafe fn weekdayFromEDaysOfWeek(eDaysOfWeek: Calendar_EDaysOfWeek) -> i32 {
    if eDaysOfWeek == Calendar::SUNDAY { 7 } else { (eDaysOfWeek as i32).wrapping_sub(1) }
}

impl JSLocale {
    /// Help function to check well-formed
    /// "(3*8alphanum) *("-" (3*8alphanum)) sequence" sequence
    /// Implemented as iteration instead of recursion to avoid stack overflow for
    /// very long input strings.
    pub unsafe fn Is38AlphaNumList(in_: basic_string_view<i8, char_traits_i8>) -> bool {
        let mut value = in_;
        loop {
            let found_dash = value.find(b'-' as i8, 0);
            if found_dash == usize::MAX {
                return IsAlphanum(value, 3, 8);
            }
            if !IsAlphanum(value.__Cr_substr_usize_usize_const_620df(0, found_dash), 3, 8) {
                return false;
            }
            value = value.__Cr_substr_usize_usize_const_620df(found_dash.wrapping_add(1), usize::MAX);
        }
    }

    /// Help function to check well-formed "3alpha"
    pub unsafe fn Is3Alpha(value: basic_string_view<i8, char_traits_i8>) -> bool { IsAlpha(value, 3, 3) }

    /// Help function to validate locale by other Intl objects.
    /// TODO(ftang) Replace the following check w/ icu::LocaleBuilder
    /// once ICU64 land in March 2019.
    pub unsafe fn StartsWithUnicodeLanguageId(value: basic_string_view<i8, char_traits_i8>) -> bool {
        // unicode_language_id =
        // unicode_language_subtag (sep unicode_script_subtag)?
        //   (sep unicode_region_subtag)? (sep unicode_variant_subtag)* ;
        if value.empty() {
            return false;
        }
        let mut tokens = vector_string_view::new();
        let _tokens = rt::guard(&raw mut tokens);
        let mut token_start: usize = 0;
        let mut token_end: usize = 0;
        while token_end < value.size() {
            if *value.op_index(token_end) as u8 == b'-' {
                vector_string_view::__Cr_emplace_back_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1091_91f09(
                    &raw mut tokens,
                    value.op_index(token_start),
                    token_end.wrapping_sub(token_start),
                );
                token_start = token_end.wrapping_add(1);
            }
            token_end = token_end.wrapping_add(1);
        }
        if token_start != token_end {
            vector_string_view::__Cr_emplace_back_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1091_91f09(
                &raw mut tokens,
                value.op_index(token_start),
                token_end.wrapping_sub(token_start),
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

/// Return false if variants contain duplicate elements, invalid delimiters, or
/// exceed ICU's maximum variants length (MAX_VARIANTS_LENGTH = 179 in uloc.cpp).
/// TODO(olivf, 557076207): Remove once mitigated upstream.
pub unsafe fn IsValidVariants(variants: basic_string_view<i8, char_traits_i8>) -> bool {
    let kMaxVariantsLength: usize = 179;
    if variants.empty() || variants.length() > kMaxVariantsLength {
        return false;
    }
    // The length of one unicode_variant_subtag is between 4-8. To have
    // duplicate or multiple subtags, the length of the variants need to be >=
    // 4+1+4 = 9.
    if variants.length() >= 9 {
        rt::local!(set, set_string);
        set_string::ctor(set);
        let _set = rt::guard(set);
        let mut start: usize = 0;
        let mut i: usize = 0;
        while i <= variants.length() {
            if i == variants.length() || *variants.op_index(i) as u8 == b'-' {
                rt::local!(subtag, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(
                    subtag,
                    variants.__Cr_substr_usize_usize_const_620df(start, i.wrapping_sub(start)),
                    rt::zeroed!(allocator<i8>),
                );
                let _subtag = rt::guard(subtag);
                transform_813c(
                    <basic_string<i8>>::__Cr_begin_97e26(subtag),
                    <basic_string<i8>>::end(subtag),
                    <basic_string<i8>>::__Cr_begin_97e26(subtag),
                    IsValidVariants_Lambda { _empty: 0 },
                );
                if !set_string::__Cr_insert_string_ref_b454c(set, subtag).second {
                    return false;
                }
                start = i.wrapping_add(1);
            } else if *variants.op_index(i) as u8 == b'_' {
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
    tag: DirectHandle<String_>,
    options: DirectHandle<JSReceiver>,
    builder: *mut LocaleBuilder,
) -> Maybe<bool> {
    if String_::length(tag.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kLocaleNotEmpty)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    rt::local!(bcp47_tag, basic_string<i8>);
    String_::ToStdString(bcp47_tag, tag.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _bcp47_tag = rt::guard(bcp47_tag);
    setLanguageTag(builder, StringPiece::new_string_ref(bcp47_tag));
    // 2. If IsStructurallyValidLanguageTag(tag) is false, throw a RangeError
    // exception.
    if !JSLocale::StartsWithUnicodeLanguageId(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        <basic_string<i8>>::__Cr_c_str_const_e0295(bcp47_tag),
    )) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(canonicalized, Locale);
    build(canonicalized, builder, &raw mut status);
    let _canonicalized = rt::guard(canonicalized);
    canonicalize(canonicalized, &raw mut status);
    if U_FAILURE(status) != 0 {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    setLocale(builder, canonicalized);
    // 3. Let language be ? GetOption(options, "language", "string", undefined,
    // undefined).
    let mut language_str = DirectHandle::<String_>::new();
    let maybe_language = GetStringOption(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_language_string_08fbf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut language_str,
    );
    if maybe_language.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_9b137();
    }
    // 4. If language is not undefined, then
    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_language) {
        rt::local!(language_stdstr, basic_string<i8>);
        String_::ToStdString(language_stdstr, language_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _language_stdstr = rt::guard(language_stdstr);
        setLanguage(builder, StringPiece::new_string_ref(language_stdstr));
        {
            rt::temp!(t_1, Locale);
            build(t_1.p(), builder, &raw mut status);
            t_1.live();
        }
        // a. If language does not match the unicode_language_subtag production,
        //    throw a RangeError exception.
        if U_FAILURE(status) != 0
            || <basic_string<i8>>::__Cr_empty_const_672c8(language_stdstr)
            || IsAlpha(<basic_string<i8>>::to_string_view(language_stdstr), 4, 4)
        {
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
    }
    // 5. Let script be ? GetOption(options, "script", "string", undefined,
    // undefined).
    let mut script_str = DirectHandle::<String_>::new();
    let maybe_script = GetStringOption(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_script_string_09231(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut script_str,
    );
    if maybe_script.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_9b137();
    }
    // 6. If script is not undefined, then
    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_script) {
        rt::local!(script_stdstr, basic_string<i8>);
        String_::ToStdString(script_stdstr, script_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _script_stdstr = rt::guard(script_stdstr);
        setScript(builder, StringPiece::new_string_ref(script_stdstr));
        {
            rt::temp!(t_2, Locale);
            build(t_2.p(), builder, &raw mut status);
            t_2.live();
        }
        // a. If script does not match the unicode_script_subtag production, throw
        //    a RangeError exception.
        if U_FAILURE(status) != 0 || <basic_string<i8>>::__Cr_empty_const_672c8(script_stdstr) {
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
    }
    // 7. Let region be ? GetOption(options, "region", "string", undefined,
    // undefined).
    let mut region_str = DirectHandle::<String_>::new();
    let maybe_region = GetStringOption(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_region_string_d445c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut region_str,
    );
    if maybe_region.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_9b137();
    }
    // 8. If region is not undefined, then
    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_region) {
        rt::local!(region_stdstr, basic_string<i8>);
        String_::ToStdString(region_stdstr, region_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _region_stdstr = rt::guard(region_stdstr);
        // a. If region does not match the region production, throw a RangeError
        // exception.
        setRegion(builder, StringPiece::new_string_ref(region_stdstr));
        {
            rt::temp!(t_3, Locale);
            build(t_3.p(), builder, &raw mut status);
            t_3.live();
        }
        if U_FAILURE(status) != 0 || <basic_string<i8>>::__Cr_empty_const_672c8(region_stdstr) {
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
    }
    // 8. Let variants be ? GetOption(options, "variants", string, empty,
    // GetLocaleVariants(baseName)).
    let mut variants_str = DirectHandle::<String_>::new();
    let maybe_variants = GetStringOption(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_variants_string_0408c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut variants_str,
    );
    if maybe_variants.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_9b137();
    }
    // 9. If variants is not undefined, then
    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_variants) {
        // a. If variants is the empty String, throw a RangeError exception.
        // b. Let lowerVariants be the ASCII-lowercase of variants.
        rt::local!(variants_stdstr, basic_string<i8>);
        String_::ToStdString(variants_stdstr, variants_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _variants_stdstr = rt::guard(variants_stdstr);
        // e. If variantSubtags contains any duplicate elements, throw a
        // RangeError exception.
        // Check IsValidVariants before builder->setVariant() so overlong variants
        // do not produce a bogus icu::Locale inside LocaleBuilder::build().
        if !IsValidVariants(<basic_string<i8>>::to_string_view(variants_stdstr)) {
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
        // c. Let variantSubtags be StringSplitToList(lowerVariants, "-").
        // d. For each element variant of variantSubtags, do
        // i. If variant cannot be matched by the unicode_variant_subtag Unicode
        // locale nonterminal, throw a RangeError exception.
        setVariant(builder, StringPiece::new_string_ref(variants_stdstr));
        rt::local!(built, Locale);
        build(built, builder, &raw mut status);
        let _built = rt::guard(built);
        if U_FAILURE(status) != 0 || Locale::isBogus(built) != 0 {
            return v8_Just_T_148_b0ff5::<bool>(false);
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
    v8_Just_T_148_b0ff5::<bool>(true)
}

impl JSLocale {
    /// Creates locale object with properties derived from input locale string
    /// and options.
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locale_str: DirectHandle<String_>,
        options: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(builder, LocaleBuilder);
        icu_78_ctor_00728(builder);
        let _builder = rt::guard(builder);
        let maybe_apply = ApplyOptionsToTag(isolate, locale_str, options, builder);
        if maybe_apply.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_apply) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kLocaleBadParameters)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let maybe_insert = InsertOptionsIntoLocale(isolate, options, builder);
        if maybe_insert.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let mut status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        build(icu_locale, builder, &raw mut status);
        let _icu_locale = rt::guard(icu_locale);
        canonicalize(icu_locale, &raw mut status);
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_insert)
            || U_FAILURE(status) != 0
            || Locale::isBogus(icu_locale) != 0
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kLocaleBadParameters)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 31. Set locale.[[Locale]] to r.[[locale]].
        let managed_locale = Managed::<Locale>::From(
            isolate,
            0,
            <shared_ptr<Locale>>::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let locale =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_icu_locale(
            locale.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_locale.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(locale)
    }
}

pub unsafe fn Construct(isolate: *mut Isolate, icu_locale: *const Locale) -> MaybeDirectHandle<JSLocale> {
    let managed_locale = Managed::<Locale>::From(
        isolate,
        0,
        <shared_ptr<Locale>>::new_Locale_0(icu_78_clone_const_19204(icu_locale)),
        allocation_type::kYoung,
    );
    let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
        Context::intl_locale_function(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
        ),
        isolate,
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(
        isolate,
        constructor,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
    )
    .internal_To_T_const_85_50569(&raw mut map)
    {
        return MaybeDirectHandle::<JSLocale>::new_NullMaybeType(kNullMaybe);
    }
    let locale = DirectHandle::<JSLocale>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        JSObject,
        JSLocale,
    >(
        Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
        SourceLocation::CurrentIfDebug(),
    ));
    JSLocale::set_icu_locale(
        locale.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        managed_locale.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    MaybeDirectHandle::<JSLocale>::new_T_259::<JSLocale>(locale)
}

impl JSLocale {
    pub unsafe fn Maximize(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        // ICU has limitation on the length of the locale while addLikelySubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::local!(source, Locale);
        icu_78_ctor_Locale_ref_4c688(
            source,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _source = rt::guard(source);
        rt::local!(result, Locale);
        createFromName(result, getBaseName(source));
        let _result = rt::guard(result);
        let mut status = U_ZERO_ERROR;
        addLikelySubtags(result, &raw mut status);
        if rt::strlen(getBaseName(source)) != rt::strlen(getBaseName(result)) {
            // Base name is changed
            if rt::strlen(getBaseName(source)) != rt::strlen(icu_78_getName_const_1aa0f(source)) {
                // the source has extensions, get the extensions from the source.
                {
                    rt::temp!(t_2, LocaleBuilder);
                    rt::temp!(t_1, Locale);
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
                                            rt::local!(v_3, StringPiece);
                                            icu_78_ctor_i8_ptr_0e3bd(v_3, getLanguage(result));
                                            *v_3
                                        },
                                    ),
                                    {
                                        rt::local!(v_4, StringPiece);
                                        icu_78_ctor_i8_ptr_0e3bd(v_4, getCountry(result));
                                        *v_4
                                    },
                                ),
                                {
                                    rt::local!(v_5, StringPiece);
                                    icu_78_ctor_i8_ptr_0e3bd(v_5, getScript(result));
                                    *v_5
                                },
                            ),
                            {
                                rt::local!(v_6, StringPiece);
                                icu_78_ctor_i8_ptr_0e3bd(v_6, getVariant(result));
                                *v_6
                            },
                        ),
                        &raw mut status,
                    );
                    icu_78_op_assign_Locale_ref_b9a73(result, t_1.live());
                }
            }
        } else {
            // Base name is not changed
            icu_78_op_assign_Locale_ref_38e3d(result, source);
        }
        if U_FAILURE(status) != 0 || Locale::isBogus(result) != 0 {
            // Due to https://unicode-org.atlassian.net/browse/ICU-21639
            // Valid but super long locale will fail. Just throw here for now.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kLocaleBadParameters)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        Construct(isolate, result)
    }

    pub unsafe fn Minimize(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        // ICU has limitation on the length of the locale while minimizeSubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::local!(source, Locale);
        icu_78_ctor_Locale_ref_4c688(
            source,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _source = rt::guard(source);
        rt::local!(result, Locale);
        createFromName(result, getBaseName(source));
        let _result = rt::guard(result);
        let mut status = U_ZERO_ERROR;
        minimizeSubtags(result, &raw mut status);
        if strcmp(getBaseName(source), getBaseName(result)) != 0 {
            // Base name is changed
            if rt::strlen(getBaseName(source)) != rt::strlen(icu_78_getName_const_1aa0f(source)) {
                // the source has extensions, get the extensions from the source.
                {
                    rt::temp!(t_2, LocaleBuilder);
                    rt::temp!(t_1, Locale);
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
                                            rt::local!(v_3, StringPiece);
                                            icu_78_ctor_i8_ptr_0e3bd(v_3, getLanguage(result));
                                            *v_3
                                        },
                                    ),
                                    {
                                        rt::local!(v_4, StringPiece);
                                        icu_78_ctor_i8_ptr_0e3bd(v_4, getCountry(result));
                                        *v_4
                                    },
                                ),
                                {
                                    rt::local!(v_5, StringPiece);
                                    icu_78_ctor_i8_ptr_0e3bd(v_5, getScript(result));
                                    *v_5
                                },
                            ),
                            {
                                rt::local!(v_6, StringPiece);
                                icu_78_ctor_i8_ptr_0e3bd(v_6, getVariant(result));
                                *v_6
                            },
                        ),
                        &raw mut status,
                    );
                    icu_78_op_assign_Locale_ref_b9a73(result, t_1.live());
                }
            }
        } else {
            // Base name is not changed
            icu_78_op_assign_Locale_ref_38e3d(result, source);
        }
        if U_FAILURE(status) != 0 || Locale::isBogus(result) != 0 {
            // Due to https://unicode-org.atlassian.net/browse/ICU-21639
            // Valid but super long locale will fail. Just throw here for now.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kLocaleBadParameters)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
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
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut status = U_ZERO_ERROR;
    let mut ext = rt::room!(basic_string<i8>);
    Locale::getUnicodeKeywordValue_string(
        &raw mut ext,
        locale,
        {
            rt::local!(v_1, StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(v_1, unicode_key);
            *v_1
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const ext) {
        let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const ext),
                allocation_type::kYoung,
            ),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        return MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
    }
    status = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_165(
        icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_3051f(
            key,
            locale,
            commonly_used as i8,
            &raw mut status,
        ),
    );
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::temp!(t_2, __Cr_function_fn_2cd9a);
        rt::temp!(t_3, __Cr_function_8eaa9<*const i8>);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_67fb3(
            t_2.p(),
            GetKeywordValuesFromLocale_Lambda::<Calendar> { unicode_key, _of: std::marker::PhantomData },
        );
        Intl::ToJSArray(
            isolate,
            t_2.live(),
            enumeration.get(),
            {
                <__Cr_function_8eaa9<*const i8>>::__Cr_ctor_fn_void_fn_647_284a5(t_3.p(), removes);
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
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut status = U_ZERO_ERROR;
    let mut ext = rt::room!(basic_string<i8>);
    Locale::getUnicodeKeywordValue_string(
        &raw mut ext,
        locale,
        {
            rt::local!(v_1, StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(v_1, unicode_key);
            *v_1
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const ext) {
        let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const ext),
                allocation_type::kYoung,
            ),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        return MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
    }
    status = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_165(
        icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3(
            key,
            locale,
            commonly_used as i8,
            &raw mut status,
        ),
    );
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::temp!(t_2, __Cr_function_fn_2cd9a);
        rt::temp!(t_3, __Cr_function_8eaa9<*const i8>);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_af6ea(
            t_2.p(),
            GetKeywordValuesFromLocale_Lambda::<Collator> { unicode_key, _of: std::marker::PhantomData },
        );
        Intl::ToJSArray(
            isolate,
            t_2.live(),
            enumeration.get(),
            {
                <__Cr_function_8eaa9<*const i8>>::__Cr_ctor_fn_void_fn_647_284a5(t_3.p(), removes);
                t_3.live()
            },
            sort,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeywordValuesFromLocale_Lambda<T> {
    pub unicode_key: *const i8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GetKeywordValuesFromLocale_Lambda<T> {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        <basic_string<i8>>::ctor_0(
            ret,
            uloc_toUnicodeLocaleType_78((*this).unicode_key, value),
            rt::zeroed!(allocator<i8>),
        );
    }
}

/// https://tc39.es/ecma402/#sec-canonicalunicodesubdivision
pub unsafe fn CanonicalUnicodeSubdivision(ret: *mut basic_string<i8>, icu_locale: *const Locale, key: *const i8) {
    let mut status = U_ZERO_ERROR;
    // 1. Let subdivision be UnicodeExtensionValue(locale, key).
    let mut subdivision = rt::room!(basic_string<i8>);
    Locale::getUnicodeKeywordValue_string(
        &raw mut subdivision,
        icu_locale,
        {
            rt::local!(v_1, StringPiece);
            icu_78_ctor_i8_ptr_0e3bd(v_1, key);
            *v_1
        },
        &raw mut status,
    );
    let _subdivision = rt::guard(&raw mut subdivision);
    // 2. If subdivision is ~empty~, return undefined.
    if U_FAILURE(status) != 0 || <basic_string<i8>>::__Cr_empty_const_672c8(&raw const subdivision) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
    let sub_view = <basic_string<i8>>::to_string_view(&raw const subdivision);
    let region: basic_string_view<i8, char_traits_i8> =
        if sub_view.length() >= 4 && IsDigit(sub_view.__Cr_substr_usize_usize_const_620df(0, 3), 3, 3) {
            if !IsAlphanum(sub_view.__Cr_substr_usize_usize_const_620df(3, usize::MAX), 1, 4) {
                <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            sub_view.__Cr_substr_usize_usize_const_620df(0, 3)
        } else {
            if sub_view.length() < 3
                || !IsAlpha(sub_view.__Cr_substr_usize_usize_const_620df(0, 2), 2, 2)
                || !IsAlphanum(sub_view.__Cr_substr_usize_usize_const_620df(2, usize::MAX), 1, 4)
            {
                <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            sub_view.__Cr_substr_usize_usize_const_620df(0, 2)
        };
    // 5. Let regionLocale be the string-concatenation of "und-" and region.
    // 6. Set regionLocale to CanonicalizeUnicodeLocaleId(regionLocale).
    // 7. Return GetLocaleRegion(regionLocale).
    <basic_string<i8>>::ctor_string_view_0(ret, region, rt::zeroed!(allocator<i8>));
    let _result = rt::guard(ret);
    transform_1ff2(
        <basic_string<i8>>::__Cr_begin_97e26(ret),
        <basic_string<i8>>::end(ret),
        <basic_string<i8>>::__Cr_begin_97e26(ret),
        CanonicalUnicodeSubdivision_Lambda { _empty: 0 },
    );
    core::mem::forget(_result);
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
    pub region: basic_string<i8>,
    pub region_override: basic_string<i8>,
}

impl rt::Destroy for RegionPreferenceRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionPreferenceRecord) { RegionPreferenceRecord::dtor(this) }
}

impl RegionPreferenceRecord {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).region_override);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).region);
    }
}

/// https://tc39.es/ecma402/#sec-regionpreference
pub unsafe fn RegionPreference(ret: *mut RegionPreferenceRecord, icu_locale: *const Locale) {
    // 1. Let region be GetLocaleRegion(locale).
    let country = getCountry(icu_locale);
    rt::local!(region, basic_string<i8>);
    <basic_string<i8>>::ctor_0(
        region,
        if !country.is_null() { country } else { rt::EMPTY.as_ptr() },
        rt::zeroed!(allocator<i8>),
    );
    let _region = rt::guard(region);
    // 2. If region is undefined, then
    if <basic_string<i8>>::__Cr_empty_const_672c8(region) {
        // a. Set region to CanonicalUnicodeSubdivision(locale, "sd").
        {
            rt::temp!(t_1, basic_string<i8>);
            CanonicalUnicodeSubdivision(t_1.p(), icu_locale, c"sd".as_ptr());
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(region, t_1.live());
        }
        // b. If region is undefined, then
        if <basic_string<i8>>::__Cr_empty_const_672c8(region) {
            // i. Let maximal be the result of the Add Likely Subtags algorithm
            // applied to locale. If an error is signaled, set maximal to locale.
            // ii. Set maximal to CanonicalizeUnicodeLocaleId(maximal).
            let mut status = U_ZERO_ERROR;
            rt::local!(maximal, Locale);
            icu_78_ctor_Locale_ref_4c688(maximal, icu_locale);
            let _maximal = rt::guard(maximal);
            addLikelySubtags(maximal, &raw mut status);
            if U_FAILURE(status) != 0 {
                icu_78_op_assign_Locale_ref_38e3d(maximal, icu_locale);
            }
            // iii. Set region to GetLocaleRegion(maximal).
            let max_country = getCountry(maximal);
            <basic_string<i8>>::op_assign_i8_ptr(
                region,
                if !max_country.is_null() { max_country } else { rt::EMPTY.as_ptr() },
            );
            // iv. If region is undefined, then
            if <basic_string<i8>>::__Cr_empty_const_672c8(region) {
                // 1. Set region to "001".
                <basic_string<i8>>::op_assign_i8_ptr(region, c"001".as_ptr());
            }
        }
    }
    // 3. Let regionOverride be CanonicalUnicodeSubdivision(locale, "rg").
    rt::local!(region_override, basic_string<i8>);
    CanonicalUnicodeSubdivision(region_override, icu_locale, c"rg".as_ptr());
    let _region_override = rt::guard(region_override);
    // 4. Return { [[Region]]: region, [[RegionOverride]]: regionOverride }.
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*ret).region, region);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*ret).region_override, region_override);
}

/// Applies RegionPreference(icu_locale) to construct an icu::Locale with the
/// preferred lookup region. Implements region resolution for:
/// - (CalendarsOfLocale) 2-3. Let preference be
/// RegionPreference(loc.[[Locale]]).
///   If preference.[[RegionOverride]] is not undefined, let preferredRegions be
///   « preference.[[RegionOverride]], preference.[[Region]] »; else ...
/// - (HourCyclesOfLocale) 2-3. Let preference be
/// RegionPreference(loc.[[Locale]]).
///   If preference.[[RegionOverride]] is not undefined, let preferredRegions be
///   « preference.[[RegionOverride]], preference.[[Region]] »; else ...
/// - (WeekInfoOfLocale) 1-5. Let preference be RegionPreference(loc.[[Locale]]).
///   Select lookupRegion based on regionOverride or region.
pub unsafe fn ApplyRegionPreference(ret: *mut Locale, icu_locale: *const Locale) {
    rt::local!(pref, RegionPreferenceRecord);
    RegionPreference(pref, icu_locale);
    let _pref = rt::guard(pref);
    rt::local!(lookup_region, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        lookup_region,
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*pref).region_override) {
            &raw mut (*pref).region_override
        } else {
            &raw mut (*pref).region
        },
    );
    let _lookup_region = rt::guard(lookup_region);
    let mut status = U_ZERO_ERROR;
    rt::local!(res, Locale);
    {
        rt::temp!(t_1, LocaleBuilder);
        icu_78_ctor_00728(t_1.p());
        build(
            res,
            setRegion(setLocale(t_1.live(), icu_locale), StringPiece::new_string_ref(lookup_region)),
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
) -> MaybeDirectHandle<JSArray> {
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
    pub unsafe fn GetCalendars(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        {
            rt::temp!(t_1, Locale);
            ApplyRegionPreference(t_1.p(), icu_locale);
            CalendarsForLocale(isolate, t_1.live(), true, false)
        }
    }
}

impl Intl {
    pub unsafe fn AvailableCalendars(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
        rt::local!(icu_locale, Locale);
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
    pub unsafe fn GetCollations(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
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

    pub unsafe fn GetHourCycles(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        // Let preferred be loc.[[HourCycle]].
        // Let locale be loc.[[Locale]].
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        let factory = Isolate::factory(isolate);
        // Assert: locale matches the unicode_locale_id production.

        // Let list be a List of 1 or more hour cycle identifiers, which must be
        // String values indicating either the 12-hour format ("h11", "h12") or the
        // 24-hour format ("h23", "h24"), sorted in descending preference of those in
        // common use in the locale for date and time formatting.

        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut status = U_ZERO_ERROR;
        let mut ext = rt::room!(basic_string<i8>);
        Locale::getUnicodeKeywordValue_string(
            &raw mut ext,
            icu_locale,
            {
                rt::local!(v_1, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_1, c"hc".as_ptr());
                *v_1
            },
            &raw mut status,
        );
        let _ext = rt::guard(&raw mut ext);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const ext) {
            let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const ext),
                    allocation_type::kYoung,
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            return MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
                factory,
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
        }
        status = U_ZERO_ERROR;
        let mut generator: unique_ptr_DateTimePatternGenerator = {
            rt::temp!(t_2, Locale);
            ApplyRegionPreference(t_2.p(), icu_locale);
            unique_ptr_DateTimePatternGenerator::new_165(icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(
                t_2.live(),
                &raw mut status,
            ))
        };
        let _generator = rt::guard(&raw mut generator);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        let hc = getDefaultHourCycle(generator.op_arrow(), &raw mut status);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        let mut hour_cycle = DirectHandle::<String_>::new();
        match hc {
            UDAT_HOUR_CYCLE_11 => {
                hour_cycle = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_h11_string_46b94(factory as *mut FactoryBase<Factory>),
                );
            }
            UDAT_HOUR_CYCLE_12 => {
                hour_cycle = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_h12_string_f20c4(factory as *mut FactoryBase<Factory>),
                );
            }
            UDAT_HOUR_CYCLE_23 => {
                hour_cycle = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_h23_string_1f92c(factory as *mut FactoryBase<Factory>),
                );
            }
            UDAT_HOUR_CYCLE_24 => {
                hour_cycle = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_h24_string_78921(factory as *mut FactoryBase<Factory>),
                );
            }
            _ => {}
        }
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(hour_cycle.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn GetNumberingSystems(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        // Let preferred be loc.[[NumberingSystem]].

        // Let locale be loc.[[Locale]].
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            ),
        );
        let _icu_locale = rt::guard(icu_locale);
        let factory = Isolate::factory(isolate);
        // Assert: locale matches the unicode_locale_id production.

        // Let list be a List of 1 or more numbering system identifiers, which must be
        // String values conforming to the type sequence from UTS 35 Unicode Locale
        // Identifier, section 3.2, sorted in descending preference of those in common
        // use in the locale for formatting numeric values.

        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let mut status = U_ZERO_ERROR;
        let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut numbering_system = rt::room!(basic_string<i8>);
        Locale::getUnicodeKeywordValue_string(
            &raw mut numbering_system,
            icu_locale,
            {
                rt::local!(v_1, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_1, c"nu".as_ptr());
                *v_1
            },
            &raw mut status,
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const numbering_system) {
            {
                rt::temp!(t_2, basic_string<i8>);
                Intl::GetNumberingSystem(t_2.p(), icu_locale);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut numbering_system, t_2.live());
            }
        }
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const numbering_system),
                allocation_type::kYoung,
            ),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn GetTimeZones(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Object> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]])

        // Let locale be loc.[[Locale]].
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(
            icu_locale,
            Managed_Ptr::<Locale>::op_deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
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
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            );
        }
        // Return TimeZonesOfLocale(loc).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.

        // Let region be the substring of locale corresponding to the
        // unicode_region_subtag production of the unicode_language_id.

        // Let list be a List of 1 or more time zone identifiers, which must be String
        // values indicating a Zone or Link name of the IANA Time Zone Database,
        // sorted in descending preference of those in common use in region.
        let mut status = U_ZERO_ERROR;
        let mut enumeration = unique_ptr_StringEnumeration::new_165(createTimeZoneIDEnumeration(
            UCAL_ZONE_TYPE_CANONICAL,
            region,
            std::ptr::null::<i32>(),
            &raw mut status,
        ));
        let _enumeration = rt::guard(&raw mut enumeration);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_267::<JSArray>(Intl::ToJSArray(
            isolate,
            &mut rt::scoped(__Cr_function_fn_2cd9a::__Cr_new_mutrtcvoid_aab7f(std::ptr::null_mut::<rt::c_void>())).0,
            enumeration.get(),
            &mut rt::scoped(<__Cr_function_8eaa9<*const i8>>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            true,
        ))
    }

    pub unsafe fn GetTextInfo(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSObject> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]]).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.

        let factory = Isolate::factory(isolate);
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Let dir be "ltr".
        let dir: DirectHandle<String_> = {
            rt::temp!(t_1, Managed_Ptr<Locale>);
            *t_1.p() = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            );
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                if isRightToLeft(Managed_Ptr::<Locale>::op_arrow(t_1.live())) != 0 {
                    FactoryBase::<Factory>::internal_rtl_string_bbb2b(factory as *mut FactoryBase<Factory>)
                } else {
                    FactoryBase::<Factory>::internal_ltr_string_64457(factory as *mut FactoryBase<Factory>)
                },
            )
        };
        // Perform ! CreateDataPropertyOrThrow(info, "direction", dir).
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(info), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_direction_string_d3c21(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(dir), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, info, factory->direction_string(), dir, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(info)
    }

    pub unsafe fn GetWeekInfo(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSObject> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]]).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.
        let factory = Isolate::factory(isolate);
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut status = U_ZERO_ERROR;
        let mut calendar: unique_ptr_Calendar = {
            rt::temp!(t_2, Managed_Ptr<Locale>);
            rt::temp!(t_1, Locale);
            ApplyRegionPreference(
                t_1.p(),
                Managed_Ptr::<Locale>::op_deref({
                    *t_2.p() = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                        Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    );
                    t_2.live()
                }),
            );
            unique_ptr_Calendar::new_165(icu_78_createInstance_Locale_ref_UErrorCode_ref_4e055(
                t_1.live(),
                &raw mut status,
            ))
        };
        let _calendar = rt::guard(&raw mut calendar);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
        }
        // Let fd be the weekday value indicating which day of the week is considered
        // the 'first' day, for calendar purposes, in the locale.
        let fd = weekdayFromEDaysOfWeek(getFirstDayOfWeek(calendar.op_arrow()));
        // Let wi be ! WeekInfoOfLocale(loc).
        // Let we be ! CreateArrayFromList( wi.[[Weekend]] ).
        let mut wi = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, FixedArray>(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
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
            if UCAL_WEEKDAY
                != ((**(this_3 as *const *const Calendar_vtable)).getDayOfWeekType)(this_3, day, &raw mut status)
            {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    wi.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
        let we = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(wi),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
        }
        // Perform ! CreateDataPropertyOrThrow(info, "firstDay", fd).
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(info), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_firstDay_string_ca691(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, fd)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, info, factory->firstDay_string(), factory->NewNumberFromInt(fd), Just(kDontThrow)) .FromJust()");
        // Perform ! CreateDataPropertyOrThrow(info, "weekend", we).
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(info), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_weekend_string_a578b(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<JSArray>(we), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, info, factory->weekend_string(), we, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(info)
    }

    pub unsafe fn Language(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
            Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let mut language = getLanguage(Managed_Ptr::<Locale>::op_arrow(&raw mut icu_locale));
        if rt::strlen(language) == 0 {
            language = JSLocale_Language_kUnd.p() as *const i8;
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                language,
                allocation_type::kYoung,
            ),
        )
    }
}

pub static JSLocale_Language_kUnd: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"und"));

impl JSLocale {
    pub unsafe fn Script(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
            Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let script = getScript(Managed_Ptr::<Locale>::op_arrow(&raw mut icu_locale));
        if rt::strlen(script) == 0 {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            );
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                script,
                allocation_type::kYoung,
            ),
        )
    }

    pub unsafe fn Variants(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::local!(variants, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            variants,
            getVariant(Managed_Ptr::<Locale>::op_arrow(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            )),
            rt::zeroed!(allocator<i8>),
        );
        let _variants = rt::guard(variants);
        if <basic_string<i8>>::__Cr_length_const_f9999(variants) == 0 {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            );
        }
        // icu::Locale::getVariants() return the variants in upper case characters
        // with '_', we need to convert it to lower case and '-' before return.
        transform_728d(
            <basic_string<i8>>::__Cr_begin_97e26(variants),
            <basic_string<i8>>::end(variants),
            <basic_string<i8>>::__Cr_begin_97e26(variants),
            JSLocale_Variants_Lambda { _empty: 0 },
        );
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::__Cr_c_str_const_e0295(variants),
                allocation_type::kYoung,
            ),
        )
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
    pub unsafe fn Region(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
            Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let region = getCountry(Managed_Ptr::<Locale>::op_arrow(&raw mut icu_locale));
        if rt::strlen(region) == 0 {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            );
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                region,
                allocation_type::kYoung,
            ),
        )
    }

    pub unsafe fn BaseName(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<String_> {
        rt::local!(icu_locale, Locale);
        createFromName(
            icu_locale,
            getBaseName(Managed_Ptr::<Locale>::op_arrow(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
                    Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
                .0,
            )),
        );
        let _icu_locale = rt::guard(icu_locale);
        let mut base_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, Maybe<basic_string<i8>>);
            Intl::ToLanguageTag(t_1.p(), icu_locale);
            Maybe::<basic_string<i8>>::v8_FromJust_7221e(&raw mut base_name, t_1.live());
        }
        let _base_name = rt::guard(&raw mut base_name);
        DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const base_name),
                allocation_type::kYoung,
            ),
        )
    }

    pub unsafe fn Calendar(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        UnicodeKeywordValue(isolate, locale, c"ca".as_ptr())
    }

    pub unsafe fn CaseFirst(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        UnicodeKeywordValue(isolate, locale, c"kf".as_ptr())
    }

    pub unsafe fn Collation(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        UnicodeKeywordValue(isolate, locale, c"co".as_ptr())
    }

    pub unsafe fn FirstDayOfWeek(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        UnicodeKeywordValue(isolate, locale, c"fw".as_ptr())
    }

    pub unsafe fn HourCycle(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        UnicodeKeywordValue(isolate, locale, c"hc".as_ptr())
    }

    pub unsafe fn Numeric(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
            Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_locale = rt::guard(&raw mut icu_locale);
        let mut status = U_ZERO_ERROR;
        let mut numeric = rt::room!(basic_string<i8>);
        Locale::getUnicodeKeywordValue_string(
            &raw mut numeric,
            Managed_Ptr::<Locale>::op_arrow(&raw mut icu_locale),
            {
                rt::local!(v_1, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_1, c"kn".as_ptr());
                *v_1
            },
            &raw mut status,
        );
        let _numeric = rt::guard(&raw mut numeric);
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
            FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                factory as *mut FactoryBase<Factory>,
                op_eq_i8_char_traits_i8_allocator_i8(&raw const numeric, c"true".as_ptr()),
            ),
        )
    }

    pub unsafe fn NumberingSystem(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        UnicodeKeywordValue(isolate, locale, c"nu".as_ptr())
    }

    pub unsafe fn ToString(ret: *mut basic_string<i8>, locale: DirectHandle<Self>) {
        let mut icu_locale = Managed::<Locale>::ptr::<{ kIcuLocaleTag }>(
            Self::icu_locale(locale.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_locale = rt::guard(&raw mut icu_locale);
        {
            rt::temp!(t_1, Maybe<basic_string<i8>>);
            Intl::ToLanguageTag(t_1.p(), Managed_Ptr::<Locale>::op_deref(&raw mut icu_locale));
            Maybe::<basic_string<i8>>::v8_FromJust_7221e(ret, t_1.live());
        }
    }

    pub unsafe fn ToString_Isolate_ptr(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<String_> {
        rt::local!(locale_str, basic_string<i8>);
        Self::ToString(locale_str, locale);
        let _locale_str = rt::guard(locale_str);
        DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::__Cr_c_str_const_e0295(locale_str),
                allocation_type::kYoung,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLocale {
    pub base: JSObject,
    pub icu_locale_: TaggedMember<Foreign>,
}

impl JSLocale {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
