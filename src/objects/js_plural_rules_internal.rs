// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-internal.cc, src/objects/js-plural-rules-internal.h

use std::ptr;
use crate::imports;
use crate::imports::{
    assign, assign_move_unlocalized_number_formatter, construct_copy, construct_from_f64,
    construct_move_localized_number_formatter, construct_with_language, dispose_27, for_locale, format_double,
    format_formattable_range, get_base_name, get_keywords, locale, rounding_mode_move_2, select,
    select_formatted_number_range, strcmp, to_skeleton,
};
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{Maybe, just};
use crate::lib::algorithm::for_each_wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR, u_failure};
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    LocalizedNumberFormatter, NumberFormatterSettings, UnlocalizedNumberFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::plurrule::PluralRules;
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::UNUM_ROUND_HALFUP;
use crate::lib::third_party::icu::source::i18n::unicode::upluralrules::{UPLURAL_TYPE_CARDINAL, UPLURAL_TYPE_ORDINAL};
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationHint, AllocationType, ShouldThrow};
use crate::src::copies::lib::memory::make_unique_with_args_icu4_c_plural_rules_backend;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::intl_objects::{CompactDisplay, Intl, IntlNotation, NumberFormatDigitOptions, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRulesType;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{lib::third_party::icu::source::common::unicode::utypes::u_success};

/// Abstract backend interface for Intl.PluralRules (ICU4C vs ICU4X).
/// The active backend is selected once at construction time in
/// PluralRulesInternal::Create so callers of JSPluralRules do not need to
/// branch on backend flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesInternal {
    pub vptr: Ptr<rt::Table>,
}

impl PluralRulesInternal {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::PluralRulesInternal;

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PLURAL_RULES_INTERNAL_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PluralRulesInternalVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        type_info: ptr::null(),
        slots: PluralRulesInternalVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            select: |p0, p1, p2| rt::pure_virtual(),
            select_range: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            populate_resolved_options: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub unsafe fn create_icu_plural_rules(
    isolate: Ptr<Isolate>,
    icu_locale: Ptr<Locale>,
    type_: JSPluralRulesType,
    pl: Ptr<unique_ptr<PluralRules, default_delete<PluralRules>>>,
) -> bool {
    // Make formatter from options. Numbering system is added
    // to the locale as Unicode extension (if it was specified at all).
    let mut status = U_ZERO_ERROR;
    let mut icu_type = UPLURAL_TYPE_CARDINAL;
    if matches!(type_, JSPluralRulesType::ORDINAL) {
        icu_type = UPLURAL_TYPE_ORDINAL;
        // DCHECK_EQ(JSPluralRules::Type::CARDINAL, type);
    }
    rt::scoped!(unique_ptr<PluralRules, default_delete<PluralRules>>, plural_rules = unique_ptr::<PluralRules, default_delete<PluralRules>>::with_ptr(Ptr::new(for_locale(icu_locale.raw(), icu_type, status.p().raw()))));
    if u_failure(status) != 0 {
        return false;
    }
    // DCHECK_NOT_NULL(plural_rules.get());
    pl.assign_move::<(), (), ()>(plural_rules.p());
    true
}

pub unsafe fn create_icu_number_formatter(
    ret: Ptr<LocalizedNumberFormatter>,
    icu_locale: Ptr<Locale>,
    notation: IntlNotation,
    compact_display: CompactDisplay,
    digit_options: Ptr<NumberFormatDigitOptions>,
) {
    rt::local!(settings, UnlocalizedNumberFormatter);
    {
        rt::temp!(t, UnlocalizedNumberFormatter);
        *t.p().m() = rt::zeroed!(UnlocalizedNumberFormatter);
        t.p().construct();
        rounding_mode_move_2(
            settings.raw(),
            t.live().raw() as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
            UNUM_ROUND_HALFUP,
        );
    }
    let _settings = rt::guard(settings);
    // The default notation in ICU is Simple, which mapped from STANDARD
    // so we can skip setting it.
    if !matches!(notation, IntlNotation::STANDARD) {
        let mut t = Intl::to_icu_notation(notation, compact_display);
        rt::temp!(t_2, UnlocalizedNumberFormatter);
        imports::notation(
            t_2.p().raw(),
            settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
            t.p().raw(),
        );
        assign_move_unlocalized_number_formatter(settings.raw(), t_2.live().raw());
    }
    {
        rt::object!(
            UnlocalizedNumberFormatter,
            t = JSNumberFormat::set_digit_options_to_formatter(settings, digit_options)
        );
        assign_move_unlocalized_number_formatter(settings.raw(), t.raw());
    }
    locale(ret.raw(), settings.raw(), icu_locale.raw());
}

pub unsafe fn create_data_property_for_options(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSObject>,
    value: DirectHandle<Object, Handle<Object>>,
    key: Ptr<i8>,
) {
    let key_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(key, AllocationType::Young),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::from_direct_handle_js_object(options),
        DirectHandle::from_direct_handle(key_str),
        value,
        just(ShouldThrow::DontThrow),
    );
    // DCHECK(maybe.from_just());
}

pub unsafe fn create_data_property_for_options_i32(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSObject>,
    value: i32,
    key: Ptr<i8>,
) {
    let value_smi = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(value), isolate);
    create_data_property_for_options(isolate, options, DirectHandle::from_direct_handle_smi(value_smi), key);
}

pub unsafe fn populate_resolved_options_from_skeleton(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSObject>,
    skeleton: Ptr<UnicodeString>,
    plural_categories: DirectHandle<FixedArray>,
) {
    let factory = isolate.factory();
    let notation = Intl::notation_from_skeleton(skeleton);
    check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.notation_string()), DirectHandle::from_direct_handle(Intl::notation_as_string(isolate, notation)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
    if matches!(notation, IntlNotation::COMPACT) {
        // https://github.com/tc39/ecma402/issues/1031
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.compact_display_string()), DirectHandle::from_direct_handle(Intl::compact_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    }
    create_data_property_for_options_i32(
        isolate,
        options,
        JSNumberFormat::minimum_integer_digits_from_skeleton(skeleton),
        c"minimumIntegerDigits".p(),
    );
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    if JSNumberFormat::significant_digits_from_skeleton(skeleton, min.p(), max.p()) {
        create_data_property_for_options_i32(isolate, options, min, c"minimumSignificantDigits".p());
        create_data_property_for_options_i32(isolate, options, max, c"maximumSignificantDigits".p());
    } else {
        JSNumberFormat::fraction_digits_from_skeleton(skeleton, min.p(), max.p());
        create_data_property_for_options_i32(isolate, options, min, c"minimumFractionDigits".p());
        create_data_property_for_options_i32(isolate, options, max, c"maximumFractionDigits".p());
    }
    // 7. Perform ! CreateDataProperty(options, "pluralCategories",
    // create_array_from_list(pluralCategories)).
    let plural_categories_value = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
        DirectHandle::from_direct_handle_fixed_array(plural_categories),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    create_data_property_for_options(
        isolate,
        options,
        DirectHandle::from_direct_handle_js_array(plural_categories_value),
        c"pluralCategories".p(),
    );
    check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.rounding_increment_string()), JSNumberFormat::rounding_increment(isolate, skeleton), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), JSNumberFormat::RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.rounding_mode_string()), DirectHandle::from_direct_handle(JSNumberFormat::rounding_mode_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), JSNumberFormat::RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.rounding_priority_string()), DirectHandle::from_direct_handle(JSNumberFormat::rounding_priority_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), JSNumberFormat::RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
    check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.trailing_zero_display_string()), DirectHandle::from_direct_handle(JSNumberFormat::trailing_zero_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), JSNumberFormat::TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICU4CPluralRulesBackend {
    pub base: PluralRulesInternal,
    pub icu_plural_rules: unique_ptr<PluralRules, default_delete<PluralRules>>,
    pub icu_number_formatter: LocalizedNumberFormatter,
}

rt::derives!(ICU4CPluralRulesBackend, base: PluralRulesInternal);

impl ICU4CPluralRulesBackend {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ICU4CPluralRulesBackendVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        dispose_27(self.icu_number_formatter.p().raw());
        self.icu_plural_rules.destroy::<(), (), (), ()>();
        PluralRulesInternal::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut icu_plural_rules: unique_ptr<PluralRules, default_delete<PluralRules>>,
        icu_number_formatter: Ptr<LocalizedNumberFormatter>,
    ) {
        let _icu_plural_rules = rt::guard(icu_plural_rules.p());
        *self.p().cast::<PluralRulesInternal>().m() = PluralRulesInternal::new();
        self.m().vptr = Ptr::new(rt::table!(ICU4_C_PLURAL_RULES_BACKEND_VTABLE));
        self.m().icu_plural_rules = unique_ptr::new_move(icu_plural_rules.p());
        construct_move_localized_number_formatter(self.icu_number_formatter.p().raw(), icu_number_formatter.raw());
    }

    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        resolved_locale: Ptr<ResolvedLocale>,
        type_: JSPluralRulesType,
        notation: IntlNotation,
        compact_display: CompactDisplay,
        digit_options: Ptr<NumberFormatDigitOptions>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), resolved_locale.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        rt::scoped!(unique_ptr<PluralRules, default_delete<PluralRules>>, icu_plural_rules = unique_ptr::<PluralRules, default_delete<PluralRules>>::new());
        let mut success = create_icu_plural_rules(isolate, icu_locale, type_, icu_plural_rules.p());
        if !success || eq_unique_ptr(icu_plural_rules, Ptr::null()) {
            // Remove extensions and try again.
            rt::local!(no_extension_locale, Locale);
            construct_with_language(
                no_extension_locale.raw(),
                get_base_name(icu_locale.raw()),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            let _no_extension_locale = rt::guard(no_extension_locale);
            success = create_icu_plural_rules(isolate, no_extension_locale, type_, icu_plural_rules.p());
            assign(icu_locale.raw(), no_extension_locale.raw());
            if !success || eq_unique_ptr(icu_plural_rules, Ptr::null()) {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
        }
        rt::object!(
            LocalizedNumberFormatter,
            icu_number_formatter = create_icu_number_formatter(icu_locale, notation, compact_display, digit_options)
        );
        make_unique_with_args_icu4_c_plural_rules_backend(icu_plural_rules.p(), icu_number_formatter)
    }

    #[inline]
    pub unsafe fn select(&self, isolate: Ptr<Isolate>, number: f64) -> MaybeDirectHandle<String> {
        let mut status = U_ZERO_ERROR;
        rt::local!(formatted_number, FormattedNumber);
        format_double(formatted_number.raw(), self.icu_number_formatter.p().raw(), number, status.p().raw());
        let _formatted_number = rt::guard(formatted_number);
        rt::dcheck!(u_success(status) != 0);
        rt::local!(result, UnicodeString);
        select(result.raw(), self.icu_plural_rules.arrow().raw(), formatted_number.raw(), status.p().raw());
        let _result = rt::guard(result);
        rt::dcheck!(u_success(status) != 0);
        MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
    }

    #[inline]
    pub unsafe fn select_range(
        &self,
        isolate: Ptr<Isolate>,
        locale_str: Tagged<String>,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle<String> {
        rt::object!(
            Maybe<LocalizedNumberRangeFormatter>,
            maybe_range_formatter =
                JSNumberFormat::get_range_formatter(isolate, locale_str, self.icu_number_formatter.p())
        );
        if maybe_range_formatter.is_empty_2() {
            return MaybeDirectHandle::<String>::new();
        }
        rt::object!(
            LocalizedNumberRangeFormatter,
            nrfmt = maybe_range_formatter.from_just_localized_number_range_formatter()
        );
        let mut status = U_ZERO_ERROR;
        rt::local!(formatted, FormattedNumberRange);
        {
            rt::temp!(t, Formattable);
            construct_from_f64(t.p().raw(), x);
            rt::temp!(t_2, Formattable);
            format_formattable_range(
                formatted.raw(),
                nrfmt.raw(),
                t.live().raw(),
                ({
                    construct_from_f64(t_2.p().raw(), y);
                    t_2.live()
                })
                .raw(),
                status.p().raw(),
            );
        }
        let _formatted = rt::guard(formatted);
        rt::dcheck!(u_success(status) != 0);
        rt::local!(result, UnicodeString);
        select_formatted_number_range(
            result.raw(),
            self.icu_plural_rules.arrow().raw(),
            formatted.raw(),
            status.p().raw(),
        );
        let _result = rt::guard(result);
        rt::dcheck!(u_success(status) != 0);
        MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
    }

    #[inline]
    pub unsafe fn populate_resolved_options(&self, isolate: Ptr<Isolate>, options: DirectHandle<JSObject>) {
        let mut status = U_ZERO_ERROR;
        rt::local!(skeleton, UnicodeString);
        to_skeleton(skeleton.raw(), self.icu_number_formatter.base.p().raw(), status.p().raw());
        let _skeleton = rt::guard(skeleton);
        rt::dcheck!(u_success(status) != 0);
        // 6. Let pluralCategories be a List of Strings containing all possible
        // results of PluralRuleSelect for the selected locale pr.[[Locale]], sorted
        // according to the following order: "zero", "one", "two", "few", "many",
        // "other".
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, categories = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keywords(self.icu_plural_rules.arrow().raw(), status.p().raw()))));
        rt::dcheck!(u_success(status) != 0);
        let object = categories.arrow();
        let mut count: i32 = ((*object.cast::<Ptr<StringEnumerationVtable>>()).count)(object.raw(), status.p().raw());
        rt::dcheck!(u_success(status) != 0);
        let mut factory = isolate.factory();
        let mut plural_categories = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        rt::scoped!(
            vector<Ptr<i8>, allocator<Ptr<i8>>>,
            categories_2 = vector::from_initializer_list(initializer_list::of(&[
                c"zero".p(),
                c"one".p(),
                c"two".p(),
                c"few".p(),
                c"many".p(),
                c"other".p()
            ]))
        );
        let mut index: i32 = 0;
        for_each_wrap_iter(
            categories_2.cbegin(),
            categories_2.cend(),
            PopulateResolvedOptionsClosure {
                categories: categories.p(),
                status: status.p(),
                count: count.p(),
                factory: factory.p(),
                plural_categories: plural_categories.p(),
                index: index.p(),
            },
        );
        rt::dcheck!(count == index);
        populate_resolved_options_from_skeleton(isolate, options, skeleton, plural_categories);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopulateResolvedOptionsClosure {
    pub categories: Ptr<unique_ptr<StringEnumeration, default_delete<StringEnumeration>>>,
    pub status: Ptr<UErrorCode>,
    pub count: Ptr<i32>,
    pub factory: Ptr<Ptr<Factory>>,
    pub plural_categories: Ptr<DirectHandle<FixedArray>>,
    pub index: Ptr<i32>,
}

impl PopulateResolvedOptionsClosure {
    #[inline]
    pub unsafe fn call(&self, val: Ptr<i8>) {
        let object = self.categories.arrow();
        ((*object.cast::<Ptr<StringEnumerationVtable>>()).reset)(object.raw(), self.status.raw());
        rt::dcheck!(u_success(*self.status) != 0);
        let mut i: i32 = 0;
        while i < *self.count {
            let mut len: i32 = 0;
            let object_2 = self.categories.arrow();
            let cat = Ptr::new(((*object_2.cast::<Ptr<StringEnumerationVtable>>()).next)(
                object_2.raw(),
                len.p().raw(),
                self.status.raw(),
            ));
            rt::dcheck!(u_success(*self.status) != 0);
            if cat.is_null() {
                break;
            }
            if strcmp(val.raw(), cat.raw()) == 0 {
                let value_string = <DirectHandle<String>>::from_handle(
                    (*self.factory).new_string_from_ascii_checked(val, AllocationType::Young),
                );
                self.plural_categories.set_value(
                    {
                        let v = *self.index;
                        *self.index.m() = v.wrapping_add(1);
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
        type_info: ptr::null(),
        slots: ICU4CPluralRulesBackendVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            select: |p0, p1, p2| unsafe { (*p0).select(Ptr::new(p1), p2) },
            select_range: |p0, p1, p2, p3, p4| unsafe { (*p0).select_range(Ptr::new(p1), rt::same_bytes(p2), p3, p4) },
            populate_resolved_options: |p0, p1, p2| unsafe {
                (*p0).populate_resolved_options(Ptr::new(p1), rt::same_bytes(p2))
            },
        },
    },));

impl PluralRulesInternal {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        resolved_locale: Ptr<ResolvedLocale>,
        type_: JSPluralRulesType,
        notation: IntlNotation,
        compact_display: CompactDisplay,
        digit_options: Ptr<NumberFormatDigitOptions>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(ICU4CPluralRulesBackend::create(
                isolate,
                resolved_locale,
                type_,
                notation,
                compact_display,
                digit_options,
            ))
            .0,
        ))
    }
}
