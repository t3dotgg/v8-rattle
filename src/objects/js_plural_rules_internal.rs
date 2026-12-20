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
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_LocalizedNumberRangeFormatter, Maybe_bool};
use crate::lib::__algorithm::for_each::for_each_8bbe;
use crate::lib::initializer_list::initializer_list_const_i8_ptr;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumeration_vtable};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    LocalizedNumberFormatter, Notation, NumberFormatterSettings_UnlocalizedNumberFormatter, UnlocalizedNumberFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::UNUM_ROUND_HALFUP;
use crate::lib::third_party::icu::source::i18n::unicode::upluralrules::{
    UPLURAL_TYPE_CARDINAL, UPLURAL_TYPE_ORDINAL, UPluralType,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationHint, allocation_type, kDontThrow};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_0fa0, op_eq_PluralRules_9378, unique_ptr_ICU4CPluralRulesBackend, unique_ptr_PluralRules,
    unique_ptr_PluralRulesInternal, unique_ptr_StringEnumeration,
};
use crate::src::copies::lib::__vector::vector::vector_const_i8_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_JSArray, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, DirectHandle_Smi, DirectHandle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::intl_objects::{
    Intl, Intl_CompactDisplay, Intl_Notation, Intl_NumberFormatDigitOptions, Intl_ResolvedLocale, intl_notation,
};
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_plural_rules::{JSPluralRules_Type, js_plural_rules_type};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, Tagged_String_};

pub unsafe fn CreateICUPluralRules(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    type_: JSPluralRules_Type,
    pl: *mut unique_ptr_PluralRules,
) -> bool {
    // Make formatter from options. Numbering system is added
    // to the locale as Unicode extension (if it was specified at all).
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut icu_type: UPluralType = UPLURAL_TYPE_CARDINAL;
    if type_ == js_plural_rules_type::ORDINAL {
        icu_type = UPLURAL_TYPE_ORDINAL;
    }
    let mut plural_rules = unique_ptr_PluralRules::new_default_delete_PluralRules_0_PluralRules_ptr(forLocale(
        icu_locale,
        icu_type,
        &raw mut status,
    ));
    let _plural_rules = rt::guard(&raw mut plural_rules);
    if U_FAILURE(status) != 0 {
        return false;
    }
    unique_ptr_PluralRules::op_assign(pl, &raw mut plural_rules);
    true
}

pub unsafe fn CreateICUNumberFormatter(
    ret: *mut LocalizedNumberFormatter,
    icu_locale: *const Locale,
    notation: Intl_Notation,
    compact_display: Intl_CompactDisplay,
    digit_options: *const Intl_NumberFormatDigitOptions,
) {
    rt::large!(settings, UnlocalizedNumberFormatter);
    {
        rt::large_temp!(t_1, UnlocalizedNumberFormatter);
        *t_1.p() = rt::zeroed!(UnlocalizedNumberFormatter);
        UnlocalizedNumberFormatter::ctor(t_1.p());
        number_roundingMode_UNumberFormatRoundingMode_daca7(
            settings,
            t_1.live() as *mut NumberFormatterSettings_UnlocalizedNumberFormatter,
            UNUM_ROUND_HALFUP,
        );
    }
    let _settings = rt::guard(settings);
    // The default notation in ICU is Simple, which mapped from STANDARD
    // so we can skip setting it.
    if notation != intl_notation::STANDARD {
        {
            let mut t_3 = rt::room!(Notation);
            rt::large_temp!(t_2, UnlocalizedNumberFormatter);
            crate::imports::notation(t_2.p(), settings as *const NumberFormatterSettings_UnlocalizedNumberFormatter, {
                t_3 = Intl::ToICUNotation(notation, compact_display);
                &raw const t_3
            });
            op_assign_UnlocalizedNumberFormatter_ref(settings, t_2.live())
        };
    }
    {
        rt::large_temp!(t_4, UnlocalizedNumberFormatter);
        JSNumberFormat::SetDigitOptionsToFormatter(t_4.p(), settings, digit_options);
        op_assign_UnlocalizedNumberFormatter_ref(settings, t_4.live())
    };
    locale_const(ret, settings, icu_locale);
}

pub unsafe fn CreateDataPropertyForOptions_DirectHandle_Object(
    isolate: *mut Isolate,
    options: DirectHandle_JSObject,
    value: DirectHandle_Object,
    key: *const i8,
) {
    let key_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        key,
        allocation_type::kYoung,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    let maybe = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
        DirectHandle_Name::new_String__DirectHandle_String_(key_str),
        value,
        Just_ShouldThrow_148(kDontThrow),
    );
}

pub unsafe fn CreateDataPropertyForOptions(
    isolate: *mut Isolate,
    options: DirectHandle_JSObject,
    value: i32,
    key: *const i8,
) {
    let value_smi = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(value), isolate);
    CreateDataPropertyForOptions_DirectHandle_Object(
        isolate,
        options,
        DirectHandle_Object::new_Smi_DirectHandle_Smi(value_smi),
        key,
    );
}

pub unsafe fn PopulateResolvedOptionsFromSkeleton(
    isolate: *mut Isolate,
    options: DirectHandle_JSObject,
    skeleton: *const UnicodeString,
    plural_categories: DirectHandle_FixedArray,
) {
    let factory = Isolate::factory(isolate);
    let notation = Intl::NotationFromSkeleton(skeleton);
    rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::notation_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(Intl::NotationAsString(isolate, notation)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
    if notation == intl_notation::COMPACT {
        rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::compactDisplay_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(Intl::CompactDisplayString(isolate, skeleton)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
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
    let plural_categories_value = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(plural_categories),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    CreateDataPropertyForOptions_DirectHandle_Object(
        isolate,
        options,
        DirectHandle_Object::new_JSArray_DirectHandle_JSArray(plural_categories_value),
        c"pluralCategories".as_ptr(),
    );
    rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::roundingIncrement_string(factory as *mut FactoryBase_Factory)), JSNumberFormat::RoundingIncrement(isolate, skeleton), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), JSNumberFormat::RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::roundingMode_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(JSNumberFormat::RoundingModeString(isolate, skeleton)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), JSNumberFormat::RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::roundingPriority_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(JSNumberFormat::RoundingPriorityString(isolate, skeleton)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), JSNumberFormat::RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    rt::check!(Maybe_bool::FromJust(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options), DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::trailingZeroDisplay_string(factory as *mut FactoryBase_Factory)), DirectHandle_Object::new_String__DirectHandle_String_(JSNumberFormat::TrailingZeroDisplayString(isolate, skeleton)), Just_ShouldThrow_148(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), JSNumberFormat::TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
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
    pub Select: unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, f64) -> MaybeDirectHandle_String_,
    pub SelectRange:
        unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, usize, f64, f64) -> MaybeDirectHandle_String_,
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
        unique_ptr_PluralRules::dtor(&raw mut (*this).icu_plural_rules_);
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
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*resolved_locale).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut icu_plural_rules = unique_ptr_PluralRules::new_default_delete_PluralRules_0();
        let _icu_plural_rules = rt::guard(&raw mut icu_plural_rules);
        let mut success = CreateICUPluralRules(isolate, icu_locale, type_, &raw mut icu_plural_rules);
        if !success || op_eq_PluralRules_9378(icu_plural_rules, std::ptr::null_mut::<rt::c_void>()) {
            // Remove extensions and try again.
            rt::large!(no_extension_locale, Locale);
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
            if !success || op_eq_PluralRules_9378(icu_plural_rules, std::ptr::null_mut::<rt::c_void>()) {
                return unique_ptr_ICU4CPluralRulesBackend::new_6555(std::ptr::null_mut::<rt::c_void>());
            }
        }
        rt::large!(icu_number_formatter, LocalizedNumberFormatter);
        CreateICUNumberFormatter(icu_number_formatter, icu_locale, notation, compact_display, digit_options);
        let _icu_number_formatter = rt::guard(icu_number_formatter);
        make_unique_0fa0(&raw mut icu_plural_rules, icu_number_formatter)
    }

    #[inline]
    pub unsafe fn Select(this: *const Self, isolate: *mut Isolate, number: f64) -> MaybeDirectHandle_String_ {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut formatted_number = rt::room!(FormattedNumber);
        formatDouble(&raw mut formatted_number, &raw const (*this).icu_number_formatter_, number, &raw mut status);
        let _formatted_number = rt::guard(&raw mut formatted_number);
        rt::large!(result, UnicodeString);
        select(result, (*this).icu_plural_rules_.op_arrow(), &raw const formatted_number, &raw mut status);
        let _result = rt::guard(result);
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Intl::ToString(isolate, result))
    }

    #[inline]
    pub unsafe fn SelectRange(
        this: *const Self,
        isolate: *mut Isolate,
        locale_str: Tagged_String_,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle_String_ {
        rt::large!(maybe_range_formatter, Maybe_LocalizedNumberRangeFormatter);
        JSNumberFormat::GetRangeFormatter(
            maybe_range_formatter,
            isolate,
            locale_str,
            &raw const (*this).icu_number_formatter_,
        );
        let _maybe_range_formatter = rt::guard(maybe_range_formatter);
        if Maybe_LocalizedNumberRangeFormatter::IsEmpty(maybe_range_formatter) {
            return MaybeDirectHandle_String_::new();
        }
        rt::large!(nrfmt, LocalizedNumberRangeFormatter);
        Maybe_LocalizedNumberRangeFormatter::FromJust(nrfmt, maybe_range_formatter);
        let _nrfmt = rt::guard(nrfmt);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut formatted = rt::room!(FormattedNumberRange);
        {
            rt::large_temp!(t_1, Formattable);
            rt::large_temp!(t_2, Formattable);
            icu_78_ctor_f64(t_1.p(), x);
            formatFormattableRange(
                &raw mut formatted,
                nrfmt,
                t_1.live(),
                {
                    icu_78_ctor_f64(t_2.p(), y);
                    t_2.live()
                },
                &raw mut status,
            );
        }
        let _formatted = rt::guard(&raw mut formatted);
        rt::large!(result, UnicodeString);
        select_FormattedNumberRange_ref(
            result,
            (*this).icu_plural_rules_.op_arrow(),
            &raw const formatted,
            &raw mut status,
        );
        let _result = rt::guard(result);
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Intl::ToString(isolate, result))
    }

    #[inline]
    pub unsafe fn PopulateResolvedOptions(this: *const Self, isolate: *mut Isolate, options: DirectHandle_JSObject) {
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(skeleton, UnicodeString);
        toSkeleton(skeleton, &raw const (*this).icu_number_formatter_.base, &raw mut status);
        let _skeleton = rt::guard(skeleton);
        // 6. Let pluralCategories be a List of Strings containing all possible
        // results of PluralRuleSelect for the selected locale pr.[[Locale]], sorted
        // according to the following order: "zero", "one", "two", "few", "many",
        // "other".
        let mut categories =
            unique_ptr_StringEnumeration::new_65b6(getKeywords((*this).icu_plural_rules_.op_arrow(), &raw mut status));
        let _categories = rt::guard(&raw mut categories);
        let this_1 = categories.op_arrow() as *const StringEnumeration;
        let mut count: i32 = ((**(this_1 as *const *const StringEnumeration_vtable)).count)(this_1, &raw mut status);
        let mut factory = Isolate::factory(isolate);
        let mut plural_categories = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            count as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut kCategories = rt::room!(vector_const_i8_ptr);
        vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
            &raw mut kCategories,
            initializer_list_const_i8_ptr {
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
        let _kCategories = rt::guard(&raw mut kCategories);
        let mut index: i32 = 0;
        for_each_8bbe(
            vector_const_i8_ptr::cbegin(&raw const kCategories),
            vector_const_i8_ptr::cend(&raw const kCategories),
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
    pub plural_categories: *mut DirectHandle_FixedArray,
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
                let value_string = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    *(*this).factory as *mut FactoryBase_Factory,
                    val,
                    allocation_type::kYoung,
                ));
                TaggedArrayBase_FixedArray_Object::set(
                    (*(*this).plural_categories).op_arrow().op_arrow().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    {
                        let v_3 = *(*this).index;
                        *(*this).index = v_3.wrapping_add(1);
                        v_3
                    } as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(value_string.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                break;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl PluralRulesInternal {
    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        resolved_locale: *const Intl_ResolvedLocale,
        type_: JSPluralRules_Type,
        notation: Intl_Notation,
        compact_display: Intl_CompactDisplay,
        digit_options: *const Intl_NumberFormatDigitOptions,
    ) -> unique_ptr_PluralRulesInternal {
        unique_ptr_PluralRulesInternal::new_1df1(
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

// Abstract backend interface for Intl.PluralRules (ICU4C vs ICU4X).
// The active backend is selected once at construction time in
// PluralRulesInternal::Create so callers of JSPluralRules do not need to
// branch on backend flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesInternal_vtable {
    pub destroy: unsafe fn(*mut PluralRulesInternal),
    pub delete: unsafe fn(*mut PluralRulesInternal),
    pub Select: unsafe fn(*const PluralRulesInternal, *mut Isolate, f64) -> MaybeDirectHandle_String_,
    pub SelectRange: unsafe fn(*const PluralRulesInternal, *mut Isolate, usize, f64, f64) -> MaybeDirectHandle_String_,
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
