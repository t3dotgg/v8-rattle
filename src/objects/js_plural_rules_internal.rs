// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-internal.cc, src/objects/js-plural-rules-internal.h

use crate::imports::{
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, forLocale, formatDouble, formatFormattableRange, getBaseName, getKeywords,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_f64, icu_78_op_assign_Locale_ref_38e3d, locale_const,
    number_ctor_LocalizedNumberFormatter_ref_998b0, number_dtor_cb80a,
    number_roundingMode_UNumberFormatRoundingMode_daca7, op_assign_UnlocalizedNumberFormatter_ref, select,
    select_FormattedNumberRange_ref, strcmp, toSkeleton,
};
use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_ICU4CPluralRulesBackend, unique_ptr_PluralRules,
    unique_ptr_PluralRulesInternal, unique_ptr_StringEnumeration,
};
use crate::lib::__vector::vector::vector_const_i8_ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumeration_vtable};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    LocalizedNumberFormatter, Notation, NumberFormatterSettings, UnlocalizedNumberFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::plurrule::PluralRules;
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::UNUM_ROUND_HALFUP;
use crate::lib::third_party::icu::source::i18n::unicode::upluralrules::{UPLURAL_TYPE_CARDINAL, UPLURAL_TYPE_ORDINAL};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationHint, ShouldThrow, allocation_type, kDontThrow};
use crate::src::copies::lib::__algorithm::for_each::for_each_8bbe;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_0fa0;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::intl_objects::{
    Intl, Intl_CompactDisplay, Intl_Notation, Intl_NumberFormatDigitOptions, Intl_ResolvedLocale, intl_notation,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::{JSPluralRules_Type, js_plural_rules_type};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};

pub unsafe fn CreateICUPluralRules(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    type_: JSPluralRules_Type,
    pl: *mut unique_ptr_PluralRules,
) -> bool {
    // Make formatter from options. Numbering system is added
    // to the locale as Unicode extension (if it was specified at all).
    let mut status = U_ZERO_ERROR;
    let mut icu_type = UPLURAL_TYPE_CARDINAL;
    if type_ == js_plural_rules_type::ORDINAL {
        icu_type = UPLURAL_TYPE_ORDINAL;
    }
    let mut plural_rules = unique_ptr_PluralRules::new_165(forLocale(icu_locale, icu_type, &raw mut status));
    let _plural_rules = rt::guard(&raw mut plural_rules);
    if U_FAILURE(status) != 0 {
        return false;
    }
    unique_ptr_PluralRules::op_assign_unique_ptr_PluralRules_ref(pl, &raw mut plural_rules);
    true
}

pub unsafe fn CreateICUNumberFormatter(
    ret: *mut LocalizedNumberFormatter,
    icu_locale: *const Locale,
    notation: Intl_Notation,
    compact_display: Intl_CompactDisplay,
    digit_options: *const Intl_NumberFormatDigitOptions,
) {
    rt::local!(settings, UnlocalizedNumberFormatter);
    {
        rt::temp!(t_1, UnlocalizedNumberFormatter);
        *t_1.p() = rt::zeroed!(UnlocalizedNumberFormatter);
        UnlocalizedNumberFormatter::ctor(t_1.p());
        number_roundingMode_UNumberFormatRoundingMode_daca7(
            settings,
            t_1.live() as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
            UNUM_ROUND_HALFUP,
        );
    }
    let _settings = rt::guard(settings);
    // The default notation in ICU is Simple, which mapped from STANDARD
    // so we can skip setting it.
    if notation != intl_notation::STANDARD {
        {
            let mut t_3 = rt::room!(Notation);
            rt::temp!(t_2, UnlocalizedNumberFormatter);
            crate::imports::notation(
                t_2.p(),
                settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                {
                    t_3 = Intl::ToICUNotation(notation, compact_display);
                    &raw const t_3
                },
            );
            op_assign_UnlocalizedNumberFormatter_ref(settings, t_2.live());
        }
    }
    {
        rt::temp!(t_4, UnlocalizedNumberFormatter);
        JSNumberFormat::SetDigitOptionsToFormatter(t_4.p(), settings, digit_options);
        op_assign_UnlocalizedNumberFormatter_ref(settings, t_4.live());
    }
    locale_const(ret, settings, icu_locale);
}

pub unsafe fn CreateDataPropertyForOptions_DirectHandle_Object(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    value: DirectHandle<Object>,
    key: *const i8,
) {
    let key_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            key,
            allocation_type::kYoung,
        ),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
        DirectHandle::<Name>::new_T_669::<String_>(key_str),
        value,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
    );
}

pub unsafe fn CreateDataPropertyForOptions(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    value: i32,
    key: *const i8,
) {
    let value_smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(value), isolate);
    CreateDataPropertyForOptions_DirectHandle_Object(
        isolate,
        options,
        DirectHandle::<Object>::new_T_669::<Smi>(value_smi),
        key,
    );
}

pub unsafe fn PopulateResolvedOptionsFromSkeleton(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    skeleton: *const UnicodeString,
    plural_categories: DirectHandle<FixedArray>,
) {
    let factory = Isolate::factory(isolate);
    let notation = Intl::NotationFromSkeleton(skeleton);
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_notation_string_43281(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Intl::NotationAsString(isolate, notation)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
    if notation == intl_notation::COMPACT {
        // https://github.com/tc39/ecma402/issues/1031
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_compactDisplay_string_1f4ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Intl::CompactDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    }
    CreateDataPropertyForOptions(
        isolate,
        options,
        JSNumberFormat::MinimumIntegerDigitsFromSkeleton(skeleton),
        c"minimumIntegerDigits".as_ptr(),
    );
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    if JSNumberFormat::SignificantDigitsFromSkeleton(skeleton, &raw mut min, &raw mut max) {
        CreateDataPropertyForOptions(isolate, options, min, c"minimumSignificantDigits".as_ptr());
        CreateDataPropertyForOptions(isolate, options, max, c"maximumSignificantDigits".as_ptr());
    } else {
        JSNumberFormat::FractionDigitsFromSkeleton(skeleton, &raw mut min, &raw mut max);
        CreateDataPropertyForOptions(isolate, options, min, c"minimumFractionDigits".as_ptr());
        CreateDataPropertyForOptions(isolate, options, max, c"maximumFractionDigits".as_ptr());
    }
    // 7. Perform ! CreateDataProperty(options, "pluralCategories",
    // CreateArrayFromList(pluralCategories)).
    let plural_categories_value = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(plural_categories),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    CreateDataPropertyForOptions_DirectHandle_Object(
        isolate,
        options,
        DirectHandle::<Object>::new_T_669::<JSArray>(plural_categories_value),
        c"pluralCategories".as_ptr(),
    );
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_roundingIncrement_string_07407(factory as *mut FactoryBase<Factory>)), JSNumberFormat::RoundingIncrement(isolate, skeleton), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), JSNumberFormat::RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_roundingMode_string_e1a70(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(JSNumberFormat::RoundingModeString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), JSNumberFormat::RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_roundingPriority_string_917c2(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(JSNumberFormat::RoundingPriorityString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), JSNumberFormat::RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_trailingZeroDisplay_string_d5786(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(JSNumberFormat::TrailingZeroDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), JSNumberFormat::TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICU4CPluralRulesBackend {
    pub base: PluralRulesInternal,
    pub icu_plural_rules_: unique_ptr_PluralRules,
    pub icu_number_formatter_: LocalizedNumberFormatter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICU4CPluralRulesBackend_vtable {
    pub destroy: unsafe fn(*mut ICU4CPluralRulesBackend),
    pub delete: unsafe fn(*mut ICU4CPluralRulesBackend),
    pub Select: unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, f64) -> MaybeDirectHandle<String_>,
    pub SelectRange:
        unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, usize, f64, f64) -> MaybeDirectHandle<String_>,
    pub PopulateResolvedOptions: unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, usize),
}

pub static ICU4CPluralRulesBackend_VTABLE: rt::Const<(rt::VTable<ICU4CPluralRulesBackend_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ICU4CPluralRulesBackend_vtable {
            destroy: ICU4CPluralRulesBackend::dtor,
            delete: |p0| unsafe {
                ICU4CPluralRulesBackend::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Select: ICU4CPluralRulesBackend::Select,
            SelectRange: |p0, p1, p2, p3, p4| unsafe {
                ICU4CPluralRulesBackend::SelectRange(p0, p1, rt::same_bytes(p2), p3, p4)
            },
            PopulateResolvedOptions: |p0, p1, p2| unsafe {
                ICU4CPluralRulesBackend::PopulateResolvedOptions(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl ICU4CPluralRulesBackend {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        number_dtor_cb80a(&raw mut (*this).icu_number_formatter_);
        unique_ptr_PluralRules::__Cr_dtor_09e5f(&raw mut (*this).icu_plural_rules_);
        PluralRulesInternal::dtor(this as *mut PluralRulesInternal);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut icu_plural_rules: unique_ptr_PluralRules,
        icu_number_formatter: *mut LocalizedNumberFormatter,
    ) {
        let _icu_plural_rules = rt::guard(&raw mut icu_plural_rules);
        *(this as *mut PluralRulesInternal) = PluralRulesInternal::new();
        (*this).base.vptr = &raw const ICU4CPluralRulesBackend_VTABLE.0.0.slots as *const rt::Table;
        (*this).icu_plural_rules_ = unique_ptr_PluralRules::new(&raw mut icu_plural_rules);
        number_ctor_LocalizedNumberFormatter_ref_998b0(&raw mut (*this).icu_number_formatter_, icu_number_formatter);
    }

    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        resolved_locale: *const Intl_ResolvedLocale,
        type_: JSPluralRules_Type,
        notation: Intl_Notation,
        compact_display: Intl_CompactDisplay,
        digit_options: *const Intl_NumberFormatDigitOptions,
    ) -> unique_ptr_ICU4CPluralRulesBackend {
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*resolved_locale).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut icu_plural_rules = unique_ptr_PluralRules::new_157();
        let _icu_plural_rules = rt::guard(&raw mut icu_plural_rules);
        let mut success = CreateICUPluralRules(isolate, icu_locale, type_, &raw mut icu_plural_rules);
        if !success
            || op_eq::<PluralRules, __Cr_default_delete_b7b17<PluralRules>>(
                icu_plural_rules,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            // Remove extensions and try again.
            rt::local!(no_extension_locale, Locale);
            ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                no_extension_locale,
                getBaseName(icu_locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            let _no_extension_locale = rt::guard(no_extension_locale);
            success = CreateICUPluralRules(isolate, no_extension_locale, type_, &raw mut icu_plural_rules);
            icu_78_op_assign_Locale_ref_38e3d(icu_locale, no_extension_locale);
            if !success
                || op_eq::<PluralRules, __Cr_default_delete_b7b17<PluralRules>>(
                    icu_plural_rules,
                    std::ptr::null_mut::<rt::c_void>(),
                )
            {
                return unique_ptr_ICU4CPluralRulesBackend::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        rt::local!(icu_number_formatter, LocalizedNumberFormatter);
        CreateICUNumberFormatter(icu_number_formatter, icu_locale, notation, compact_display, digit_options);
        let _icu_number_formatter = rt::guard(icu_number_formatter);
        make_unique_0fa0(&raw mut icu_plural_rules, icu_number_formatter)
    }

    #[inline]
    pub unsafe fn Select(this: *const Self, isolate: *mut Isolate, number: f64) -> MaybeDirectHandle<String_> {
        let mut status = U_ZERO_ERROR;
        rt::local!(formatted_number, FormattedNumber);
        formatDouble(formatted_number, &raw const (*this).icu_number_formatter_, number, &raw mut status);
        let _formatted_number = rt::guard(formatted_number);
        rt::local!(result, UnicodeString);
        select(result, (*this).icu_plural_rules_.op_arrow(), formatted_number, &raw mut status);
        let _result = rt::guard(result);
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Intl::ToString(isolate, result))
    }

    #[inline]
    pub unsafe fn SelectRange(
        this: *const Self,
        isolate: *mut Isolate,
        locale_str: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle<String_> {
        rt::local!(maybe_range_formatter, Maybe<LocalizedNumberRangeFormatter>);
        JSNumberFormat::GetRangeFormatter(
            maybe_range_formatter,
            isolate,
            locale_str,
            &raw const (*this).icu_number_formatter_,
        );
        let _maybe_range_formatter = rt::guard(maybe_range_formatter);
        if Maybe::<LocalizedNumberRangeFormatter>::v8_IsEmpty_const_0dcf9(maybe_range_formatter) {
            return MaybeDirectHandle::<String_>::new();
        }
        rt::local!(nrfmt, LocalizedNumberRangeFormatter);
        Maybe::<LocalizedNumberRangeFormatter>::v8_FromJust_const_e5b60(nrfmt, maybe_range_formatter);
        let _nrfmt = rt::guard(nrfmt);
        let mut status = U_ZERO_ERROR;
        rt::local!(formatted, FormattedNumberRange);
        {
            rt::temp!(t_1, Formattable);
            rt::temp!(t_2, Formattable);
            icu_78_ctor_f64(t_1.p(), x);
            formatFormattableRange(
                formatted,
                nrfmt,
                t_1.live(),
                {
                    icu_78_ctor_f64(t_2.p(), y);
                    t_2.live()
                },
                &raw mut status,
            );
        }
        let _formatted = rt::guard(formatted);
        rt::local!(result, UnicodeString);
        select_FormattedNumberRange_ref(result, (*this).icu_plural_rules_.op_arrow(), formatted, &raw mut status);
        let _result = rt::guard(result);
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Intl::ToString(isolate, result))
    }

    #[inline]
    pub unsafe fn PopulateResolvedOptions(this: *const Self, isolate: *mut Isolate, options: DirectHandle<JSObject>) {
        let mut status = U_ZERO_ERROR;
        rt::local!(skeleton, UnicodeString);
        toSkeleton(skeleton, &raw const (*this).icu_number_formatter_.base, &raw mut status);
        let _skeleton = rt::guard(skeleton);
        // 6. Let pluralCategories be a List of Strings containing all possible
        // results of PluralRuleSelect for the selected locale pr.[[Locale]], sorted
        // according to the following order: "zero", "one", "two", "few", "many",
        // "other".
        let mut categories =
            unique_ptr_StringEnumeration::new_165(getKeywords((*this).icu_plural_rules_.op_arrow(), &raw mut status));
        let _categories = rt::guard(&raw mut categories);
        let this_1 = categories.op_arrow() as *const StringEnumeration;
        let mut count: i32 = ((**(this_1 as *const *const StringEnumeration_vtable)).count)(this_1, &raw mut status);
        let mut factory = Isolate::factory(isolate);
        let mut plural_categories = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                count as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        rt::local!(kCategories, vector_const_i8_ptr);
        vector_const_i8_ptr::__Cr_ctor_T_494ed(
            kCategories,
            initializer_list::<*const i8> {
                __begin_: &[
                    c"zero".as_ptr(),
                    c"one".as_ptr(),
                    c"two".as_ptr(),
                    c"few".as_ptr(),
                    c"many".as_ptr(),
                    c"other".as_ptr(),
                ] as *const [*const i8; 6] as *const *const i8,
                __size_: 6,
            },
        );
        let _kCategories = rt::guard(kCategories);
        let mut index: i32 = 0;
        for_each_8bbe(
            vector_const_i8_ptr::cbegin(kCategories),
            vector_const_i8_ptr::cend(kCategories),
            ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda {
                categories: &raw mut categories,
                status: &raw mut status,
                count: &raw mut count,
                factory: &raw mut factory,
                plural_categories: &raw mut plural_categories,
                index: &raw mut index,
            },
        );
        PopulateResolvedOptionsFromSkeleton(isolate, options, skeleton, plural_categories);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda {
    pub categories: *mut unique_ptr_StringEnumeration,
    pub status: *mut UErrorCode,
    pub count: *mut i32,
    pub factory: *mut *mut Factory,
    pub plural_categories: *mut DirectHandle<FixedArray>,
    pub index: *mut i32,
}

impl ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: *const i8) {
        let this_1 = (*(*this).categories).op_arrow();
        ((**(this_1 as *const *const StringEnumeration_vtable)).reset)(this_1, (*this).status);
        let mut i: i32 = 0;
        while i < *(*this).count {
            let mut len: i32 = 0;
            let this_2 = (*(*this).categories).op_arrow();
            let cat: *const i8 =
                ((**(this_2 as *const *const StringEnumeration_vtable)).next)(this_2, &raw mut len, (*this).status);
            if cat.is_null() {
                break;
            }
            if strcmp(val, cat) == 0 {
                let value_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        *(*this).factory as *mut FactoryBase<Factory>,
                        val,
                        allocation_type::kYoung,
                    ),
                );
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    (*(*this).plural_categories).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    {
                        let v_3 = *(*this).index;
                        *(*this).index = v_3.wrapping_add(1);
                        v_3
                    } as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(value_string.internal_op_deref_const_6bcd5().base.base),
                    kDefaultMode,
                );
                break;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl PluralRulesInternal {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        resolved_locale: *const Intl_ResolvedLocale,
        type_: JSPluralRules_Type,
        notation: Intl_Notation,
        compact_display: Intl_CompactDisplay,
        digit_options: *const Intl_NumberFormatDigitOptions,
    ) -> unique_ptr_PluralRulesInternal {
        unique_ptr_PluralRulesInternal::__Cr_new_T_192_5224d::<ICU4CPluralRulesBackend>(
            &mut rt::scoped(ICU4CPluralRulesBackend::Create(
                isolate,
                resolved_locale,
                type_,
                notation,
                compact_display,
                digit_options,
            ))
            .0,
        )
    }
}

/// Abstract backend interface for Intl.PluralRules (ICU4C vs ICU4X).
/// The active backend is selected once at construction time in
/// PluralRulesInternal::Create so callers of JSPluralRules do not need to
/// branch on backend flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesInternal_vtable {
    pub destroy: unsafe fn(*mut PluralRulesInternal),
    pub delete: unsafe fn(*mut PluralRulesInternal),
    pub Select: unsafe fn(*const PluralRulesInternal, *mut Isolate, f64) -> MaybeDirectHandle<String_>,
    pub SelectRange: unsafe fn(*const PluralRulesInternal, *mut Isolate, usize, f64, f64) -> MaybeDirectHandle<String_>,
    pub PopulateResolvedOptions: unsafe fn(*const PluralRulesInternal, *mut Isolate, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesInternal {
    pub vptr: *const rt::Table,
}

pub static PluralRulesInternal_VTABLE: rt::Const<(rt::VTable<PluralRulesInternal_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PluralRulesInternal_vtable {
            destroy: PluralRulesInternal::dtor,
            delete: |p0| unsafe {
                PluralRulesInternal::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Select: |p0, p1, p2| rt::pure_virtual(),
            SelectRange: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            PopulateResolvedOptions: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl PluralRulesInternal {
    pub const kTypeID: ManagedTypeId = managed_type_id::kPluralRulesInternal;

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const PluralRulesInternal_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
