// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-internal.cc, src/objects/js-plural-rules-internal.h

use crate::imports;
use crate::imports::{
    assign, assign_move_unlocalized_number_formatter, construct_copy, construct_from_f64,
    construct_move_localized_number_formatter, construct_with_language, dispose_27, for_locale, format_double,
    format_formattable_range, get_base_name, get_keywords, locale, rounding_mode_move_2, select,
    select_formatted_number_range, strcmp, to_skeleton,
};
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{Maybe, just};
use crate::lib::algorithm::for_each_ptr___wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{Delete, allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR, u_failure};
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
use crate::lib::type_traits::CallWithArgs;
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationHint, AllocationType, ShouldThrow};
use crate::src::copies::lib::memory::make_unique_icu4_c_plural_rules_backend;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::intl_objects::{CompactDisplay, Intl, IntlNotation, NumberFormatDigitOptions, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRulesType;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};

/// Abstract backend interface for Intl.PluralRules (ICU4C vs ICU4X).
/// The active backend is selected once at construction time in
/// PluralRulesInternal::Create so callers of JSPluralRules do not need to
/// branch on backend flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesInternal {
    pub vptr: *const rt::Table,
}

impl PluralRulesInternal {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::PluralRulesInternal;

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PLURAL_RULES_INTERNAL_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PluralRulesInternalVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesInternalVtable {
    pub destroy: unsafe fn(*mut PluralRulesInternal),
    pub delete: unsafe fn(*mut PluralRulesInternal),
    pub select: unsafe fn(*const PluralRulesInternal, *mut Isolate, f64) -> MaybeDirectHandle<String>,
    pub select_range: unsafe fn(*const PluralRulesInternal, *mut Isolate, usize, f64, f64) -> MaybeDirectHandle<String>,
    pub populate_resolved_options: unsafe fn(*const PluralRulesInternal, *mut Isolate, usize),
}

pub static PLURAL_RULES_INTERNAL_VTABLE: rt::Const<(rt::VTable<PluralRulesInternalVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PluralRulesInternalVtable {
            destroy: PluralRulesInternal::destroy,
            delete: |p0| unsafe {
                PluralRulesInternal::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            select: |p0, p1, p2| rt::pure_virtual(),
            select_range: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            populate_resolved_options: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

rt::forward!(PluralRulesInternal as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn create_icu_plural_rules(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    type_: JSPluralRulesType,
    pl: *mut unique_ptr<PluralRules, default_delete<PluralRules>>,
) -> bool {
    // Make formatter from options. Numbering system is added
    // to the locale as Unicode extension (if it was specified at all).
    let mut status = U_ZERO_ERROR;
    let mut icu_type = UPLURAL_TYPE_CARDINAL;
    if matches!(type_, JSPluralRulesType::ORDINAL) {
        icu_type = UPLURAL_TYPE_ORDINAL;
    }
    rt::scoped!(unique_ptr<PluralRules, default_delete<PluralRules>>, plural_rules = unique_ptr::<PluralRules, default_delete<PluralRules>>::with_p(for_locale(icu_locale, icu_type, &raw mut status)));
    if u_failure(status) != 0 {
        return false;
    }
    unique_ptr::<PluralRules, default_delete<PluralRules>>::assign_move_plural_rules(pl, &raw mut plural_rules);
    true
}

pub unsafe fn create_icu_number_formatter(
    ret: *mut LocalizedNumberFormatter,
    icu_locale: *const Locale,
    notation: IntlNotation,
    compact_display: CompactDisplay,
    digit_options: *const NumberFormatDigitOptions,
) {
    rt::local!(settings, UnlocalizedNumberFormatter);
    {
        rt::temp!(t, UnlocalizedNumberFormatter);
        *t.p() = rt::zeroed!(UnlocalizedNumberFormatter);
        UnlocalizedNumberFormatter::construct(t.p());
        rounding_mode_move_2(
            settings,
            t.live() as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
            UNUM_ROUND_HALFUP,
        );
    }
    let _settings = rt::guard(settings);
    // The default notation in ICU is Simple, which mapped from STANDARD
    // so we can skip setting it.
    if !matches!(notation, IntlNotation::STANDARD) {
        {
            let mut t = rt::room!(Notation);
            rt::temp!(t_2, UnlocalizedNumberFormatter);
            imports::notation(t_2.p(), settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>, {
                t = Intl::to_icu_notation(notation, compact_display);
                &raw const t
            });
            assign_move_unlocalized_number_formatter(settings, t_2.live());
        }
    }
    {
        rt::temp!(t, UnlocalizedNumberFormatter);
        JSNumberFormat::set_digit_options_to_formatter(t.p(), settings, digit_options);
        assign_move_unlocalized_number_formatter(settings, t.live());
    }
    locale(ret, settings, icu_locale);
}

pub unsafe fn create_data_property_for_options(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    value: DirectHandle<Object>,
    key: *const i8,
) {
    let key_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        key,
        AllocationType::Young,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
        DirectHandle::<Name>::from_direct_handle(key_str),
        value,
        just::<ShouldThrow>(ShouldThrow::DontThrow),
    );
}

pub unsafe fn create_data_property_for_options_i32(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    value: i32,
    key: *const i8,
) {
    let value_smi = DirectHandle::<Smi>::with_object_smi(Smi::from_int(value), isolate);
    create_data_property_for_options(isolate, options, DirectHandle::<Object>::from_direct_handle_smi(value_smi), key);
}

pub unsafe fn populate_resolved_options_from_skeleton(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    skeleton: *const UnicodeString,
    plural_categories: DirectHandle<FixedArray>,
) {
    let factory = Isolate::factory(isolate);
    let notation = Intl::notation_from_skeleton(skeleton);
    check!(Maybe::<bool>::from_just_move(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::notation_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Intl::notation_as_string(isolate, notation)), just::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
    if matches!(notation, IntlNotation::COMPACT) {
        // https://github.com/tc39/ecma402/issues/1031
        check!(Maybe::<bool>::from_just_move(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::compact_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Intl::compact_display_string(isolate, skeleton)), just::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    }
    create_data_property_for_options_i32(
        isolate,
        options,
        JSNumberFormat::minimum_integer_digits_from_skeleton(skeleton),
        c"minimumIntegerDigits".as_ptr(),
    );
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    if JSNumberFormat::significant_digits_from_skeleton(skeleton, &raw mut min, &raw mut max) {
        create_data_property_for_options_i32(isolate, options, min, c"minimumSignificantDigits".as_ptr());
        create_data_property_for_options_i32(isolate, options, max, c"maximumSignificantDigits".as_ptr());
    } else {
        JSNumberFormat::fraction_digits_from_skeleton(skeleton, &raw mut min, &raw mut max);
        create_data_property_for_options_i32(isolate, options, min, c"minimumFractionDigits".as_ptr());
        create_data_property_for_options_i32(isolate, options, max, c"maximumFractionDigits".as_ptr());
    }
    // 7. Perform ! CreateDataProperty(options, "pluralCategories",
    // create_array_from_list(pluralCategories)).
    let plural_categories_value = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
        factory,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(plural_categories),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    create_data_property_for_options(
        isolate,
        options,
        DirectHandle::<Object>::from_direct_handle_js_array(plural_categories_value),
        c"pluralCategories".as_ptr(),
    );
    check!(Maybe::<bool>::from_just_move(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_increment_string::<Isolate>(factory as *mut FactoryBase<Factory>)), JSNumberFormat::rounding_increment(isolate, skeleton), just::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), JSNumberFormat::RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    check!(Maybe::<bool>::from_just_move(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_mode_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(JSNumberFormat::rounding_mode_string(isolate, skeleton)), just::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), JSNumberFormat::RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    check!(Maybe::<bool>::from_just_move(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_priority_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(JSNumberFormat::rounding_priority_string(isolate, skeleton)), just::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), JSNumberFormat::RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    check!(Maybe::<bool>::from_just_move(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::trailing_zero_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(JSNumberFormat::trailing_zero_display_string(isolate, skeleton)), just::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), JSNumberFormat::TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICU4CPluralRulesBackend {
    pub base: PluralRulesInternal,
    pub icu_plural_rules: unique_ptr<PluralRules, default_delete<PluralRules>>,
    pub icu_number_formatter: LocalizedNumberFormatter,
}

impl ICU4CPluralRulesBackend {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ICU4CPluralRulesBackendVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        dispose_27(&raw mut (*this).icu_number_formatter);
        unique_ptr::<PluralRules, default_delete<PluralRules>>::destroy_plural_rules(&raw mut (*this).icu_plural_rules);
        PluralRulesInternal::destroy(this as *mut PluralRulesInternal);
    }
}

rt::forward!(ICU4CPluralRulesBackend as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ICU4CPluralRulesBackend {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut icu_plural_rules: unique_ptr<PluralRules, default_delete<PluralRules>>,
        icu_number_formatter: *mut LocalizedNumberFormatter,
    ) {
        let _icu_plural_rules = rt::guard(&raw mut icu_plural_rules);
        *(this as *mut PluralRulesInternal) = PluralRulesInternal::new();
        (*this).base.vptr = rt::table!(ICU4_C_PLURAL_RULES_BACKEND_VTABLE);
        (*this).icu_plural_rules =
            unique_ptr::<PluralRules, default_delete<PluralRules>>::new_move(&raw mut icu_plural_rules);
        construct_move_localized_number_formatter(&raw mut (*this).icu_number_formatter, icu_number_formatter);
    }

    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        resolved_locale: *const ResolvedLocale,
        type_: JSPluralRulesType,
        notation: IntlNotation,
        compact_display: CompactDisplay,
        digit_options: *const NumberFormatDigitOptions,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*resolved_locale).icu_locale));
        rt::scoped!(unique_ptr<PluralRules, default_delete<PluralRules>>, icu_plural_rules = unique_ptr::<PluralRules, default_delete<PluralRules>>::new());
        let mut success = create_icu_plural_rules(isolate, icu_locale, type_, &raw mut icu_plural_rules);
        if !success
            || eq_unique_ptr::<PluralRules, default_delete<PluralRules>>(
                icu_plural_rules,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            // Remove extensions and try again.
            rt::object!(
                Locale,
                no_extension_locale = construct_with_language(
                    get_base_name(icu_locale),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>()
                )
            );
            success = create_icu_plural_rules(isolate, no_extension_locale, type_, &raw mut icu_plural_rules);
            assign(icu_locale, no_extension_locale);
            if !success
                || eq_unique_ptr::<PluralRules, default_delete<PluralRules>>(
                    icu_plural_rules,
                    std::ptr::null_mut::<rt::c_void>(),
                )
            {
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        rt::object!(
            LocalizedNumberFormatter,
            icu_number_formatter = create_icu_number_formatter(icu_locale, notation, compact_display, digit_options)
        );
        make_unique_icu4_c_plural_rules_backend(&raw mut icu_plural_rules, icu_number_formatter)
    }

    #[inline]
    pub unsafe fn select(this: *const Self, isolate: *mut Isolate, number: f64) -> MaybeDirectHandle<String> {
        let mut status = U_ZERO_ERROR;
        rt::object!(
            FormattedNumber,
            formatted_number = format_double(&raw const (*this).icu_number_formatter, number, &raw mut status)
        );
        rt::object!(
            UnicodeString,
            result = select((*this).icu_plural_rules.arrow(), formatted_number, &raw mut status)
        );
        MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
    }

    #[inline]
    pub unsafe fn select_range(
        this: *const Self,
        isolate: *mut Isolate,
        locale_str: Tagged<String>,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle<String> {
        rt::object!(
            Maybe<LocalizedNumberRangeFormatter>,
            maybe_range_formatter =
                JSNumberFormat::get_range_formatter(isolate, locale_str, &raw const (*this).icu_number_formatter)
        );
        if Maybe::<LocalizedNumberRangeFormatter>::is_empty_2(maybe_range_formatter) {
            return MaybeDirectHandle::<String>::new();
        }
        rt::object!(
            LocalizedNumberRangeFormatter,
            nrfmt = Maybe::<LocalizedNumberRangeFormatter>::from_just_localized_number_range_formatter(
                maybe_range_formatter
            )
        );
        let mut status = U_ZERO_ERROR;
        rt::local!(formatted, FormattedNumberRange);
        {
            rt::temp!(t, Formattable);
            rt::temp!(t_2, Formattable);
            construct_from_f64(t.p(), x);
            format_formattable_range(
                formatted,
                nrfmt,
                t.live(),
                {
                    construct_from_f64(t_2.p(), y);
                    t_2.live()
                },
                &raw mut status,
            );
        }
        let _formatted = rt::guard(formatted);
        rt::object!(
            UnicodeString,
            result = select_formatted_number_range((*this).icu_plural_rules.arrow(), formatted, &raw mut status)
        );
        MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
    }

    #[inline]
    pub unsafe fn populate_resolved_options(this: *const Self, isolate: *mut Isolate, options: DirectHandle<JSObject>) {
        let mut status = U_ZERO_ERROR;
        rt::object!(
            UnicodeString,
            skeleton = to_skeleton(&raw const (*this).icu_number_formatter.base, &raw mut status)
        );
        // 6. Let pluralCategories be a List of Strings containing all possible
        // results of PluralRuleSelect for the selected locale pr.[[Locale]], sorted
        // according to the following order: "zero", "one", "two", "few", "many",
        // "other".
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, categories = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_p(get_keywords((*this).icu_plural_rules.arrow(), &raw mut status)));
        let object = categories.arrow() as *const StringEnumeration;
        let mut count: i32 = ((**(object as *const *const StringEnumerationVtable)).count)(object, &raw mut status);
        let mut factory = Isolate::factory(isolate);
        let mut plural_categories = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        rt::scoped!(
            vector<*const i8, allocator<*const i8>>,
            categories_2 =
                vector::<*const i8, allocator<*const i8>>::from_initializer_list(initializer_list::<*const i8>::of(&[
                    c"zero".as_ptr(),
                    c"one".as_ptr(),
                    c"two".as_ptr(),
                    c"few".as_ptr(),
                    c"many".as_ptr(),
                    c"other".as_ptr()
                ]))
        );
        let mut index: i32 = 0;
        for_each_ptr___wrap_iter::<*const i8, PopulateResolvedOptionsClosure>(
            vector::<*const i8, allocator<*const i8>>::cbegin(&raw const categories_2),
            vector::<*const i8, allocator<*const i8>>::cend(&raw const categories_2),
            PopulateResolvedOptionsClosure {
                categories: &raw mut categories,
                status: &raw mut status,
                count: &raw mut count,
                factory: &raw mut factory,
                plural_categories: &raw mut plural_categories,
                index: &raw mut index,
            },
        );
        populate_resolved_options_from_skeleton(isolate, options, skeleton, plural_categories);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateResolvedOptionsClosure {
    pub categories: *mut unique_ptr<StringEnumeration, default_delete<StringEnumeration>>,
    pub status: *mut UErrorCode,
    pub count: *mut i32,
    pub factory: *mut *mut Factory,
    pub plural_categories: *mut DirectHandle<FixedArray>,
    pub index: *mut i32,
}

impl PopulateResolvedOptionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: *const i8) {
        let object = (*(*this).categories).arrow();
        ((**(object as *const *const StringEnumerationVtable)).reset)(object, (*this).status);
        let mut i: i32 = 0;
        while i < *(*this).count {
            let mut len: i32 = 0;
            let object_2 = (*(*this).categories).arrow();
            let cat: *const i8 =
                ((**(object_2 as *const *const StringEnumerationVtable)).next)(object_2, &raw mut len, (*this).status);
            if cat.is_null() {
                break;
            }
            if strcmp(val, cat) == 0 {
                let value_string =
                    DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        *(*this).factory as *mut FactoryBase<Factory>,
                        val,
                        AllocationType::Young,
                    ));
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    (*(*this).plural_categories).arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    {
                        let v = *(*this).index;
                        *(*this).index = v.wrapping_add(1);
                        v
                    } as u32,
                    TaggedObject::from_tagged_impl(value_string.deref().base.base),
                    DEFAULT_MODE,
                );
                break;
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICU4CPluralRulesBackendVtable {
    pub destroy: unsafe fn(*mut ICU4CPluralRulesBackend),
    pub delete: unsafe fn(*mut ICU4CPluralRulesBackend),
    pub select: unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, f64) -> MaybeDirectHandle<String>,
    pub select_range:
        unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, usize, f64, f64) -> MaybeDirectHandle<String>,
    pub populate_resolved_options: unsafe fn(*const ICU4CPluralRulesBackend, *mut Isolate, usize),
}

pub static ICU4_C_PLURAL_RULES_BACKEND_VTABLE: rt::Const<(rt::VTable<ICU4CPluralRulesBackendVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ICU4CPluralRulesBackendVtable {
            destroy: ICU4CPluralRulesBackend::destroy,
            delete: |p0| unsafe {
                ICU4CPluralRulesBackend::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            select: ICU4CPluralRulesBackend::select,
            select_range: |p0, p1, p2, p3, p4| unsafe {
                ICU4CPluralRulesBackend::select_range(p0, p1, rt::same_bytes(p2), p3, p4)
            },
            populate_resolved_options: |p0, p1, p2| unsafe {
                ICU4CPluralRulesBackend::populate_resolved_options(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

rt::forward!(PopulateResolvedOptionsClosure as CallWithArgs<*const i8, ()>: call(this: *const Self, val: *const i8) = Self::call);

impl PluralRulesInternal {
    pub unsafe fn create(
        isolate: *mut Isolate,
        resolved_locale: *const ResolvedLocale,
        type_: JSPluralRulesType,
        notation: IntlNotation,
        compact_display: CompactDisplay,
        digit_options: *const NumberFormatDigitOptions,
    ) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
            unique_ptr<ICU4CPluralRulesBackend, default_delete<ICU4CPluralRulesBackend>>,
            ICU4CPluralRulesBackend,
        >(
            &mut rt::scoped(ICU4CPluralRulesBackend::create(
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
