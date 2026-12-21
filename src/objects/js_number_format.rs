// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-number-format-inl.h, src/objects/js-number-format.cc, src/objects/js-number-format.h

use std::ptr;
use crate::imports;
use crate::imports::{
    adopt_symbols_2, assign_measure_unit, assign_move_formatted_number, assign_move_measure_unit,
    assign_move_unicode_string, assign_move_unlocalized_number_formatter, compact_long, compact_short, construct_5,
    construct_6, construct_8, construct_copy, construct_copy_measure_unit, construct_from_f64, construct_from_str,
    construct_from_str_2, construct_with_iso_code, construct_with_number, create_instance_by_name, engineering,
    eq_u_object, for_language_tag, for_skeleton, format_decimal, format_double, format_formattable_range,
    get_available, get_percent, get_subtype, get_type, grouping_2, increment_exact, integer_width_2, locale,
    locale_move_2, min_max_fraction, min_max_significant_digits, number_formatter_both, per_unit, power_of_ten,
    precision_2, rounding_mode, rounding_mode_move_2, scale_move, scientific, set_unicode_keyword_value, sign_2,
    simple, strcmp, temp_sub_string, to_skeleton, trailing_zero_display, ucurr_get_default_fraction_digits_78, unit_2,
    unit_width, unlimited, with_min_fraction, with_significant_digits, zero_fill_to,
};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, New, just, just_3, just_copy, just_copy_2, nothing, nothing_3};
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp, transform};
use crate::lib::array::{array, to_array_2, to_array_3, to_array_4, to_array_5};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::ctype::toupper;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, cmp, eq_wrap_iter};
use crate::lib::map::{MapMeasureUnit, ne};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::{allocator, make_shared_with_arg};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::{eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::char16ptr::ConstChar16Ptr;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::parseerr::UParseError;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_ILLEGAL_ARGUMENT_ERROR, U_ZERO_ERROR, u_failure, u_success,
};
use crate::lib::third_party::icu::source::i18n::unicode::currunit::CurrencyUnit;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValueVtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    FractionPrecision, IncrementPrecision, IntegerWidth, LocalizedNumberFormatter, Notation, NumberFormatterSettings,
    Precision, Scale, UnlocalizedNumberFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter, NumberRangeFormatterSettings, UnlocalizedNumberRangeFormatter,
};
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_NUMBER_RANGE_SPAN;
use crate::lib::third_party::icu::source::i18n::unicode::unum::UNUM_PERCENT_FIELD;
use crate::lib::third_party::icu::source::i18n::unicode::unumberformatter::{
    UNUM_ROUNDING_PRIORITY_RELAXED, UNUM_ROUNDING_PRIORITY_STRICT, UNUM_SIGN_ACCOUNTING, UNUM_SIGN_ACCOUNTING_ALWAYS,
    UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO, UNUM_SIGN_ACCOUNTING_NEGATIVE, UNUM_SIGN_ALWAYS, UNUM_SIGN_AUTO,
    UNUM_SIGN_EXCEPT_ZERO, UNUM_SIGN_NEGATIVE, UNUM_SIGN_NEVER, UNUM_TRAILING_ZERO_HIDE_IF_WHOLE,
    UNUM_UNIT_WIDTH_FULL_NAME, UNUM_UNIT_WIDTH_ISO_CODE, UNUM_UNIT_WIDTH_NARROW, UNUM_UNIT_WIDTH_SHORT,
    UNumberSignDisplay, UNumberUnitWidth,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::{
    UNUM_GROUPING_AUTO, UNUM_GROUPING_MIN2, UNUM_GROUPING_OFF, UNUM_GROUPING_ON_ALIGNED, UNUM_ROUND_CEILING,
    UNUM_ROUND_DOWN, UNUM_ROUND_FLOOR, UNUM_ROUND_HALFDOWN, UNUM_ROUND_HALFEVEN, UNUM_ROUND_HALFUP,
    UNUM_ROUND_HALF_CEILING, UNUM_ROUND_HALF_FLOOR, UNUM_ROUND_UP, UNumberFormatRoundingMode, UNumberGroupingStrategy,
};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::bounds::is_in_range_i32_i8;
use crate::src::base::lazy_instance::{DefaultConstructTrait, LazyInstanceImpl, LazyInstanceImplCheckNumberElements};
use crate::src::base::logging::{check, check_4, v8_fatal};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, MAX_SAFE_INTEGER, NewJSObjectType, ShouldThrow, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception, assign_return_on_exception_4, assign_return_on_exception_6, maybe_return,
    throw_new_error, throw_new_error_2,
};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::numbers::conversions::{ConversionFlag, string_to_bigint, string_to_double_isolate};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    is_bigint, is_js_number_format, is_js_number_format_heap_object, is_js_receiver, is_oddball, is_string,
};
use crate::src::objects::intl_objects::{
    CompactDisplay, FormatRangeSourceTracker, Intl, IntlNotation, IntlRoundingMode, Key, NumberFormatDigitOptions,
    NumberFormatSpan, Path, ResolvedLocale, RoundingType, TrailingZeroDisplay,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_string_option, get_string_option_string_view, get_string_or_boolean_option,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{Number, Union};
use crate::src::strings::char_predicates::{ascii_alpha_to_lower, is_decimal_digit, is_white_space_or_line_terminator};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNumberFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_number_formatter: TaggedMember<Foreign>,
    pub bound_format: TaggedMember<Union<JSFunction, Undefined>>,
}

rt::derives!(JSNumberFormat, base: JSObject);

impl JSNumberFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

/// IntlMathematicalValue is designed only to be used as part of
/// JSNumberFormat and can only be allocate on the stack. We place this class in
/// the header so we can write unit test code for it. Please do NOT use this
/// class outside JSNumberFormat implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlMathematicalValue {
    pub approx: f64,
    /// Number, BigInt or String
    pub value: Handle<Object>,
}

impl IntlMathematicalValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { approx: 0.0, value: Handle::new() } }
}

rt::forward!(IntlMathematicalValue as New: new() -> Self = Self::new);

impl JSNumberFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn icu_number_formatter(&self) -> Tagged<Managed<LocalizedNumberFormatter>> {
        cast::<Managed<LocalizedNumberFormatter>, Foreign, _, _>(self.icu_number_formatter.load())
    }

    #[inline]
    pub unsafe fn set_icu_number_formatter(
        &self,
        value: Tagged<Managed<LocalizedNumberFormatter>>,
        mode: WriteBarrierMode,
    ) {
        self.icu_number_formatter.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn bound_format(&self) -> TaggedUnion<Union<JSFunction, Undefined>> { self.bound_format.load_2() }

    #[inline]
    pub unsafe fn set_bound_format(&self, value: TaggedUnion<Union<JSFunction, Undefined>>, mode: WriteBarrierMode) {
        self.bound_format.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }
}

// This is to work around ICU's comparison operators not being compliant with
// clang's -Wambiguous-reversed-operator in >=C++20.

/// [[Style]] is one of the values "decimal", "percent", "currency",
/// or "unit" identifying the style of the number format.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    DECIMAL,
    PERCENT,
    CURRENCY,
    UNIT,
}

/// [[CurrencyDisplay]] is one of the values "code", "symbol", "name",
/// or "narrowSymbol" identifying the display of the currency number format.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CurrencyDisplay {
    CODE,
    SYMBOL,
    NAME,
    NARROW_SYMBOL,
}

/// [[CurrencySign]] is one of the String values "standard" or "accounting",
/// specifying whether to render negative numbers in accounting format, often
/// signified by parenthesis. It is only used when [[Style]] has the value
/// "currency" and when [[SignDisplay]] is not "never".
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CurrencySign {
    STANDARD,
    ACCOUNTING,
}

/// [[UnitDisplay]] is one of the String values "short", "narrow", or "long",
/// specifying whether to display the unit as a symbol, narrow symbol, or
/// localized long name if formatting with the "unit" style. It is
/// only used when [[Style]] has the value "unit".
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitDisplay {
    SHORT,
    NARROW,
    LONG,
}

/// [[SignDisplay]] is one of the String values "auto", "always", "never", or
/// "exceptZero", specifying whether to show the sign on negative numbers
/// only, positive and negative numbers including zero, neither positive nor
/// negative numbers, or positive and negative numbers but not zero.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignDisplay {
    AUTO,
    ALWAYS,
    NEVER,
    EXCEPT_ZERO,
    NEGATIVE,
}

/// [[UseGrouping]] is ....
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UseGrouping {
    OFF,
    MIN2,
    AUTO,
    ALWAYS,
}

pub unsafe fn to_u_number_unit_width(currency_display: CurrencyDisplay) -> UNumberUnitWidth {
    match currency_display {
        CurrencyDisplay::SYMBOL => UNUM_UNIT_WIDTH_SHORT,
        CurrencyDisplay::CODE => UNUM_UNIT_WIDTH_ISO_CODE,
        CurrencyDisplay::NAME => UNUM_UNIT_WIDTH_FULL_NAME,
        CurrencyDisplay::NARROW_SYMBOL => UNUM_UNIT_WIDTH_NARROW,
    }
}

pub unsafe fn to_u_number_unit_width_unit_display(unit_display: UnitDisplay) -> UNumberUnitWidth {
    match unit_display {
        UnitDisplay::SHORT => UNUM_UNIT_WIDTH_SHORT,
        UnitDisplay::LONG => UNUM_UNIT_WIDTH_FULL_NAME,
        UnitDisplay::NARROW => UNUM_UNIT_WIDTH_NARROW,
    }
}

pub unsafe fn to_u_number_sign_display(sign_display: SignDisplay, currency_sign: CurrencySign) -> UNumberSignDisplay {
    match sign_display {
        SignDisplay::AUTO => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING;
            }
            rt::dcheck!(matches!(currency_sign, CurrencySign::STANDARD));
            UNUM_SIGN_AUTO
        }
        SignDisplay::NEVER => UNUM_SIGN_NEVER,
        SignDisplay::ALWAYS => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING_ALWAYS;
            }
            rt::dcheck!(matches!(currency_sign, CurrencySign::STANDARD));
            UNUM_SIGN_ALWAYS
        }
        SignDisplay::EXCEPT_ZERO => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO;
            }
            rt::dcheck!(matches!(currency_sign, CurrencySign::STANDARD));
            UNUM_SIGN_EXCEPT_ZERO
        }
        SignDisplay::NEGATIVE => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING_NEGATIVE;
            }
            rt::dcheck!(matches!(currency_sign, CurrencySign::STANDARD));
            UNUM_SIGN_NEGATIVE
        }
    }
}

impl Intl {
    pub unsafe fn to_icu_notation(notation: IntlNotation, compact_display: CompactDisplay) -> Notation {
        match notation {
            IntlNotation::STANDARD => simple(),
            IntlNotation::SCIENTIFIC => scientific().base,
            IntlNotation::ENGINEERING => engineering().base,
            // 29. If notation is "compact", then
            IntlNotation::COMPACT => {
                // 29. a. Set numberFormat.[[CompactDisplay]] to compactDisplay.
                if matches!(compact_display, CompactDisplay::SHORT) {
                    return compact_short();
                }
                rt::dcheck!(matches!(compact_display, CompactDisplay::LONG));
                compact_long()
            }
        }
    }
}

pub unsafe fn to_u_number_format_rounding_mode(rounding_mode: IntlRoundingMode) -> UNumberFormatRoundingMode {
    match rounding_mode {
        IntlRoundingMode::Ceil => UNUM_ROUND_CEILING,
        IntlRoundingMode::Floor => UNUM_ROUND_FLOOR,
        IntlRoundingMode::Expand => UNUM_ROUND_UP,
        IntlRoundingMode::Trunc => UNUM_ROUND_DOWN,
        IntlRoundingMode::HalfCeil => UNUM_ROUND_HALF_CEILING,
        IntlRoundingMode::HalfFloor => UNUM_ROUND_HALF_FLOOR,
        IntlRoundingMode::HalfExpand => UNUM_ROUND_HALFUP,
        IntlRoundingMode::HalfTrunc => UNUM_ROUND_HALFDOWN,
        IntlRoundingMode::HalfEven => UNUM_ROUND_HALFEVEN,
    }
}

pub unsafe fn to_u_number_grouping_strategy(use_grouping: UseGrouping) -> UNumberGroupingStrategy {
    match use_grouping {
        UseGrouping::OFF => UNUM_GROUPING_OFF,
        UseGrouping::MIN2 => UNUM_GROUPING_MIN2,
        UseGrouping::AUTO => UNUM_GROUPING_AUTO,
        UseGrouping::ALWAYS => UNUM_GROUPING_ON_ALIGNED,
    }
}

pub unsafe fn create_unit_map(ret: Ptr<MapMeasureUnit>) {
    let mut status = U_ZERO_ERROR;
    let mut total = get_available(ptr::null_mut(), 0, status.p().raw());
    rt::dcheck!(u_failure(status) != 0);
    status = U_ZERO_ERROR;
    rt::scoped!(vector<MeasureUnit, allocator<MeasureUnit>>, units = vector::<MeasureUnit, allocator<MeasureUnit>>::with_n_2(total as usize));
    total = get_available(units.data_mut().raw(), total, status.p().raw());
    rt::dcheck!(u_success(status) != 0);
    ret.construct();
    let _map = rt::guard(ret);
    rt::object!(SetStringString, sanctioned = Intl::sanctioned_simple_units());
    let it = units.begin_mut();
    while !eq_wrap_iter(it, units.end_mut()) {
        // Need to skip none/percent
        if {
            rt::scoped!(
                string,
                t = string::with_value(Ptr::new(get_subtype(it.arrow().raw())), rt::zeroed!(allocator<i8>))
            );
            sanctioned.count_string(t.p()) > 0 && strcmp(c"none".as_ptr(), get_type(it.arrow().raw())) != 0
        } {
            let a = it.deref();
            assign_measure_unit(
                ret.index(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        Ptr::new(get_subtype(it.arrow().raw())),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ))
                .raw(),
                a.raw(),
            );
        }
        it.inc();
    }
    core::mem::forget(_map);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitFactory {
    pub vptr: Ptr<rt::Table>,
    /// std::less<> is a transparent comparator and allows for
    /// comparing against std::string_views
    pub map: MapMeasureUnit,
}

impl UnitFactory {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNIT_FACTORY_VTABLE));
        create_unit_map(self.map.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNIT_FACTORY_VTABLE));
        self.map.destroy();
    }

    /// https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    #[inline]
    pub unsafe fn create(&self, ret: Ptr<MeasureUnit>, unit_identifier: string_view) {
        // 1. If unitIdentifier is in the following list, return true.
        let found = self.map.find_mut_less(unit_identifier.p());
        if ne(found, self.map.end_mut()) {
            construct_copy_measure_unit(ret.raw(), found.arrow().second.p().raw());
            return;
        }
        // 2. Return false.
        construct_8(ret.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitFactoryVtable {
    pub destroy: unsafe fn(*mut UnitFactory),
    pub delete: unsafe fn(*mut UnitFactory),
}

pub static UNIT_FACTORY_VTABLE: rt::Const<(rt::VTable<UnitFactoryVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnitFactoryVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
pub unsafe fn is_sanctioned_unit_identifier(ret: Ptr<MeasureUnit>, unit: string_view) {
    IS_SANCTIONED_UNIT_IDENTIFIER_FACTORY.p().pointer::<32>().create(ret, unit);
}

pub static IS_SANCTIONED_UNIT_IDENTIFIER_FACTORY: rt::Global<
    LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>>,
> = rt::Global::zeroed();

/// https://tc39.es/ecma402/#sec-iswellformedunitidentifier
pub unsafe fn is_well_formed_unit_identifier(
    ret: Ptr<Maybe<pair<MeasureUnit, MeasureUnit>>>,
    isolate: Ptr<Isolate>,
    unit: string_view,
) {
    rt::object!(MeasureUnit, result = is_sanctioned_unit_identifier(unit));
    rt::local!(none, MeasureUnit);
    construct_8(none.raw());
    let _none = rt::guard(none);
    // 1. If the result of IsSanctionedUnitIdentifier(unitIdentifier) is true,
    // then
    if (*result).ne(none.cast()) {
        // a. Return true.
        rt::object!(pair = pair::<MeasureUnit, MeasureUnit>::construct_with_u1(result, none));
        just_copy_2(ret, pair);
        return;
    }
    // 2. If the substring "-per-" does not occur exactly once in unitIdentifier,
    // then
    let first_per = unit.find_str_2(c"-per-".p(), 0);
    if first_per == usize::MAX || unit.find_str_2(c"-per-".p(), first_per.wrapping_add(5)) != usize::MAX {
        // a. Return false.
        nothing_3(ret);
        return;
    }
    // 3. Let numerator be the substring of unitIdentifier from the beginning to
    // just before "-per-".
    let numerator = unit.substr_i8(0, first_per);
    // 4. If the result of IsSanctionedUnitIdentifier(numerator) is false, then
    {
        rt::object!(MeasureUnit, t = is_sanctioned_unit_identifier(numerator));
        assign_move_measure_unit(result.raw(), t.raw());
    }
    if eq_u_object(result.raw(), none.raw() as *const UObject) {
        // a. Return false.
        nothing_3(ret);
        return;
    }
    // 5. Let denominator be the substring of unitIdentifier from just after
    // "-per-" to the end.
    let denominator = unit.substr_i8(first_per.wrapping_add(5), usize::MAX);
    // 6. If the result of IsSanctionedUnitIdentifier(denominator) is false, then
    rt::object!(MeasureUnit, den_result = is_sanctioned_unit_identifier(denominator));
    if eq_u_object(den_result.raw(), none.raw() as *const UObject) {
        // a. Return false.
        nothing_3(ret);
        return;
    }
    // 7. Return true.
    rt::object!(pair = pair::<MeasureUnit, MeasureUnit>::construct_with_u1(result, den_result));
    just_copy_2(ret, pair);
}

/// ecma-402/#sec-currencydigits
/// The currency is expected to an all upper case string value.
pub unsafe fn currency_digits(currency: Ptr<UnicodeString>) -> i32 {
    let mut status = U_ZERO_ERROR;
    let fraction_digits = ucurr_get_default_fraction_digits_78(currency.get_buffer().raw(), status.p().raw()) as u32;
    // For missing currency codes, default to the most common, 2
    (if u_success(status) != 0 { fraction_digits } else { 2u32 }) as i32
}

pub unsafe fn is_a_to_z(ch: i8) -> bool { is_in_range_i32_i8(ascii_alpha_to_lower(ch as u32), b'a' as i8, b'z' as i8) }

/// https://tc39.es/ecma402/#sec-iswellformedcurrencycode
pub unsafe fn is_well_formed_currency_code(currency: Ptr<string>) -> bool {
    // Verifies that the input is a well-formed ISO 4217 currency code.
    // https://tc39.es/ecma402/#sec-currency-codes
    // 2. If the number of elements in normalized is not 3, return false.
    if currency.length() != 3 {
        return false;
    }
    // 1. Let normalized be the result of mapping currency to upper case as
    //   described in 6.1.
    //
    // 3. If normalized contains any character that is not in
    // the range "A" to "Z" (U+0041 to U+005A), return false.
    //
    // 4. Return true.
    // Don't uppercase to test. It could convert invalid code into a valid one.
    // For example \u00DFP (Eszett+P) becomes SSP.
    is_a_to_z(*currency.index(0)) && is_a_to_z(*currency.index(1)) && is_a_to_z(*currency.index(2))
}

/// Return the style as a String.
pub unsafe fn style_as_string(isolate: Ptr<Isolate>, style: Style) -> DirectHandle<String> {
    match style {
        Style::PERCENT => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().percent_string()),
        Style::CURRENCY => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().currency_string()),
        Style::UNIT => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().unit_string()),
        Style::DECIMAL => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().decimal_string()),
    }
}

/// Parse the 'currencyDisplay' from the skeleton.
pub unsafe fn currency_display_string(isolate: Ptr<Isolate>, skeleton: Ptr<UnicodeString>) -> DirectHandle<String> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-iso-code"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"unit-width-iso-code".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().code_string());
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-full-name;"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"unit-width-full-name".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().name_string());
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-narrow;
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"unit-width-narrow".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().narrow_symbol_string());
    }
    // Ex: skeleton as "currency/TWD .00 rounding-mode-half-up"
    DirectHandle::from_handle_internalized_string(isolate.factory().symbol_string_2())
}

pub unsafe fn use_grouping_from_skeleton(
    isolate: Ptr<Isolate>,
    skeleton: Ptr<UnicodeString>,
) -> DirectHandle<Object, Handle<Object>> {
    let factory = isolate.factory();
    let start: i32 = {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), (*USE_GROUPING_FROM_SKELETON_GROUP.p()).raw());
            t.live()
        })
    };
    if start >= 0 {
        rt::dcheck!(6 == rt::strlen(*USE_GROUPING_FROM_SKELETON_GROUP.p()));
        rt::local!(check, UnicodeString);
        temp_sub_string(check.raw(), skeleton.raw(), start.wrapping_add(6), i32::MAX);
        let _check = rt::guard(check);
        // Ex: skeleton as
        // .### rounding-mode-half-up group-off
        if {
            rt::temp!(t, UnicodeString);
            check.starts_with({
                construct_from_str_2(t.p().raw(), c"off".as_ptr());
                t.live()
            }) != 0
        } {
            return DirectHandle::<Object, Handle<Object>>::from_handle_false(factory.false_value());
        }
        // Ex: skeleton as
        // .### rounding-mode-half-up group-min2
        if {
            rt::temp!(t, UnicodeString);
            check.starts_with({
                construct_from_str_2(t.p().raw(), c"min2".as_ptr());
                t.live()
            }) != 0
        } {
            return DirectHandle::from_handle_internalized_string(isolate.factory().min2_string());
        }
        // Ex: skeleton as
        // .### rounding-mode-half-up group-on-aligned
        if {
            rt::temp!(t, UnicodeString);
            check.starts_with({
                construct_from_str_2(t.p().raw(), c"on-aligned".as_ptr());
                t.live()
            }) != 0
        } {
            return DirectHandle::from_handle_internalized_string(isolate.factory().always_string());
        }
    }
    // Ex: skeleton as
    // .###
    DirectHandle::from_handle_internalized_string(isolate.factory().auto_string())
}

pub static USE_GROUPING_FROM_SKELETON_GROUP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"group-".as_ptr()));

/// Parse currency code from skeleton. For example, skeleton as
/// "currency/TWD .00 rounding-mode-half-up unit-width-full-name;"
pub unsafe fn currency_from_skeleton(ret: Ptr<UnicodeString>, skeleton: Ptr<UnicodeString>) {
    let mut index: i32 = {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), CURRENCY_FROM_SKELETON_CURRENCY.p().raw() as *const i8);
            t.live()
        })
    };
    if index < 0 {
        construct_from_str_2(ret.raw(), rt::EMPTY.as_ptr());
        return;
    }
    index = index.wrapping_add(9);
    temp_sub_string(ret.raw(), skeleton.raw(), index, 3);
}

pub static CURRENCY_FROM_SKELETON_CURRENCY: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"currency/"));

impl JSNumberFormat {
    pub unsafe fn numbering_system_from_skeleton(ret: Ptr<UnicodeString>, skeleton: Ptr<UnicodeString>) {
        let mut begin: i32 = {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), NUMBERING_SYSTEM.p().raw() as *const i8);
                t.live()
            })
        };
        if begin < 0 {
            construct_from_str_2(ret.raw(), c"latn".as_ptr());
            return;
        }
        begin = begin.wrapping_add(17);
        let end: i32 = {
            rt::temp!(t, UnicodeString);
            skeleton.index_of_with_start(
                {
                    construct_from_str_2(t.p().raw(), c" ".as_ptr());
                    t.live()
                },
                begin,
            )
        };
        if end <= begin {
            temp_sub_string(ret.raw(), skeleton.raw(), begin, i32::MAX);
        } else {
            skeleton.temp_sub_string_between(ret, begin, end);
        }
    }
}

pub static NUMBERING_SYSTEM: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"numbering-system/"));

/// Return CurrencySign as string based on skeleton.
pub unsafe fn currency_sign_string(isolate: Ptr<Isolate>, skeleton: Ptr<UnicodeString>) -> DirectHandle<String> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-always" OR
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-except-zero"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"sign-accounting".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().accounting_string());
    }
    DirectHandle::from_handle_internalized_string(isolate.factory().standard_string())
}

/// Return UnitDisplay as string based on skeleton.
pub unsafe fn unit_display_string(isolate: Ptr<Isolate>, skeleton: Ptr<UnicodeString>) -> DirectHandle<String> {
    // Ex: skeleton as
    // "unit/length-meter .### rounding-mode-half-up unit-width-full-name"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"unit-width-full-name".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().long_string());
    }
    // Ex: skeleton as
    // "unit/length-meter .### rounding-mode-half-up unit-width-narrow".
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"unit-width-narrow".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().narrow_string());
    }
    // Ex: skeleton as
    // "unit/length-foot .### rounding-mode-half-up"
    DirectHandle::from_handle_internalized_string(isolate.factory().short_string())
}

impl Intl {
    /// Parse Notation from skeleton.
    pub unsafe fn notation_from_skeleton(skeleton: Ptr<UnicodeString>) -> IntlNotation {
        // Ex: skeleton as
        // "scientific .### rounding-mode-half-up"
        if {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"scientific".as_ptr());
                t.live()
            }) >= 0
        } {
            return IntlNotation::SCIENTIFIC;
        }
        // Ex: skeleton as
        // "engineering .### rounding-mode-half-up"
        if {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"engineering".as_ptr());
                t.live()
            }) >= 0
        } {
            return IntlNotation::ENGINEERING;
        }
        // Ex: skeleton as
        // "compact-short .### rounding-mode-half-up" or
        // "compact-long .### rounding-mode-half-up
        if {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"compact-".as_ptr());
                t.live()
            }) >= 0
        } {
            return IntlNotation::COMPACT;
        }
        // Ex: skeleton as
        // "unit/length-foot .### rounding-mode-half-up"
        IntlNotation::STANDARD
    }

    pub unsafe fn notation_as_string(isolate: Ptr<Isolate>, notation: IntlNotation) -> DirectHandle<String> {
        match notation {
            IntlNotation::SCIENTIFIC => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().scientific_string())
            }
            IntlNotation::ENGINEERING => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().engineering_string())
            }
            IntlNotation::COMPACT => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().compact_string())
            }
            IntlNotation::STANDARD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().standard_string())
            }
        }
    }

    /// Return CompactString as string based on skeleton.
    pub unsafe fn compact_display_string(isolate: Ptr<Isolate>, skeleton: Ptr<UnicodeString>) -> DirectHandle<String> {
        // Ex: skeleton as
        // "compact-long .### rounding-mode-half-up"
        if {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"compact-long".as_ptr());
                t.live()
            }) >= 0
        } {
            return DirectHandle::from_handle_internalized_string(isolate.factory().long_string());
        }
        // Ex: skeleton as
        // "compact-short .### rounding-mode-half-up"
        // DCHECK_GE(skeleton.indexOf("compact-short"), 0);
        DirectHandle::from_handle_internalized_string(isolate.factory().short_string())
    }
}

/// Return SignDisplay as string based on skeleton.
pub unsafe fn sign_display_string(isolate: Ptr<Isolate>, skeleton: Ptr<UnicodeString>) -> DirectHandle<String> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-never"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"sign-never".as_ptr());
            t.live()
        }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().never_string());
    }
    // Ex: skeleton as
    // ".### rounding-mode-half-up sign-always" or
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-always"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"sign-always".as_ptr());
            t.live()
        }) >= 0
            || {
                rt::temp!(t_2, UnicodeString);
                skeleton.index_of({
                    construct_from_str_2(t_2.p().raw(), c"sign-accounting-always".as_ptr());
                    t_2.live()
                }) >= 0
            }
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().always_string());
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-except-zero" or
    // "currency/TWD .00 rounding-mode-half-up sign-except-zero"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"sign-accounting-except-zero".as_ptr());
            t.live()
        }) >= 0
            || {
                rt::temp!(t_2, UnicodeString);
                skeleton.index_of({
                    construct_from_str_2(t_2.p().raw(), c"sign-except-zero".as_ptr());
                    t_2.live()
                }) >= 0
            }
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().except_zero_string());
    }
    // Ex: skeleton as
    // ".### rounding-mode-half-up sign-negative" or
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-negative"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"sign-accounting-negative".as_ptr());
            t.live()
        }) >= 0
            || {
                rt::temp!(t_2, UnicodeString);
                skeleton.index_of({
                    construct_from_str_2(t_2.p().raw(), c"sign-negative".as_ptr());
                    t_2.live()
                }) >= 0
            }
    } {
        return DirectHandle::from_handle_internalized_string(isolate.factory().negative_string());
    }
    DirectHandle::from_handle_internalized_string(isolate.factory().auto_string())
}

impl JSNumberFormat {
    /// Return RoundingMode as string based on skeleton.
    pub unsafe fn rounding_mode_string(isolate: Ptr<Isolate>, skeleton: Ptr<UnicodeString>) -> DirectHandle<String> {
        let start: i32 = {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), (*ROUNDING_MODE.p()).raw());
                t.live()
            })
        };
        if start >= 0 {
            rt::dcheck!(14 == rt::strlen(*ROUNDING_MODE.p()));
            rt::local!(check, UnicodeString);
            temp_sub_string(check.raw(), skeleton.raw(), start.wrapping_add(14), i32::MAX);
            let _check = rt::guard(check);
            // Ex: skeleton as
            // .### rounding-mode-ceiling
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"ceiling".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().ceil_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-down
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"down".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().trunc_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-floor
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"floor".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().floor_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-half-ceiling
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"half-ceiling".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().half_ceil_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-half-down
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"half-down".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().half_trunc_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-half-floor
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"half-floor".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().half_floor_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-half-up
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"half-up".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().half_expand_string());
            }
            // Ex: skeleton as
            // .### rounding-mode-up
            if {
                rt::temp!(t, UnicodeString);
                check.starts_with({
                    construct_from_str_2(t.p().raw(), c"up".as_ptr());
                    t.live()
                }) != 0
            } {
                return DirectHandle::from_handle_internalized_string(isolate.factory().expand_string());
            }
        }
        // Ex: skeleton as
        // .###
        DirectHandle::from_handle_internalized_string(isolate.factory().half_even_string())
    }
}

pub static ROUNDING_MODE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"rounding-mode-".as_ptr()));

impl JSNumberFormat {
    pub unsafe fn rounding_increment(
        isolate: Ptr<Isolate>,
        skeleton: Ptr<UnicodeString>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let mut cur: i32 = {
            rt::object!(
                t = UnicodeString::construct_from_u16(Ptr::new(
                    (const { &rt::utf16::<21>("precision-increment/") }).as_ptr() as *mut [u16; 21]
                ))
            );
            skeleton.index_of(t)
        };
        if cur < 0 {
            return DirectHandle::from_handle_number(isolate.factory().new_number_from_int(1));
        }
        cur = cur.wrapping_add(20); // length of "precision-increment/"
        let mut increment: i32 = 0;
        while cur < skeleton.length() {
            let c = skeleton.index(cur);
            cur += 1;
            if c == 46 {
                continue;
            }
            if !is_decimal_digit(c as u32) {
                break;
            }
            increment = increment.wrapping_mul(10).wrapping_add(c as i32 - b'0' as i32);
        }
        DirectHandle::from_handle_number(isolate.factory().new_number_from_int(increment))
    }

    /// Return RoundingPriority as string based on skeleton.
    pub unsafe fn rounding_priority_string(
        isolate: Ptr<Isolate>,
        skeleton: Ptr<UnicodeString>,
    ) -> DirectHandle<String> {
        let mut found: i32 = 0;
        // If #r or @r is followed by a SPACE or in the end of line.
        if {
            rt::temp!(t, UnicodeString);
            found = skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"#r".as_ptr());
                t.live()
            });
            found >= 0 || {
                rt::temp!(t_2, UnicodeString);
                found = skeleton.index_of({
                    construct_from_str_2(t_2.p().raw(), c"@r".as_ptr());
                    t_2.live()
                });
                found >= 0
            }
        } {
            if found.wrapping_add(2) == skeleton.length() || skeleton.index(found.wrapping_add(2)) == b' ' as u16 {
                return DirectHandle::from_handle_internalized_string(isolate.factory().more_precision_string());
            }
        }
        // If #s or @s is followed by a SPACE or in the end of line.
        if {
            rt::temp!(t, UnicodeString);
            found = skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"#s".as_ptr());
                t.live()
            });
            found >= 0 || {
                rt::temp!(t_2, UnicodeString);
                found = skeleton.index_of({
                    construct_from_str_2(t_2.p().raw(), c"@s".as_ptr());
                    t_2.live()
                });
                found >= 0
            }
        } {
            if found.wrapping_add(2) == skeleton.length() || skeleton.index(found.wrapping_add(2)) == b' ' as u16 {
                return DirectHandle::from_handle_internalized_string(isolate.factory().less_precision_string());
            }
        }
        DirectHandle::from_handle_internalized_string(isolate.factory().auto_string())
    }

    /// Return trailingZeroDisplay as string based on skeleton.
    pub unsafe fn trailing_zero_display_string(
        isolate: Ptr<Isolate>,
        skeleton: Ptr<UnicodeString>,
    ) -> DirectHandle<String> {
        let mut found: i32 = 0;
        if {
            rt::temp!(t, UnicodeString);
            found = skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"/w".as_ptr());
                t.live()
            });
            found >= 0
        } {
            if found.wrapping_add(2) == skeleton.length() || skeleton.index(found.wrapping_add(2)) == b' ' as u16 {
                return DirectHandle::from_handle_internalized_string(isolate.factory().strip_if_integer_string());
            }
        }
        DirectHandle::from_handle_internalized_string(isolate.factory().auto_string())
    }

    /// Helper functions shared with JSPluralRules.
    /// Return the minimum integer digits by counting the number of '0' after
    /// "integer-width/*" in the skeleton.
    /// Ex: Return 15 for skeleton as
    /// “currency/TWD .00 rounding-mode-half-up integer-width/*000000000000000”
    ///                                                                 1
    ///                                                        123456789012345
    /// Return default value as 1 if there are no "integer-width/*".
    pub unsafe fn minimum_integer_digits_from_skeleton(skeleton: Ptr<UnicodeString>) -> i32 {
        // count the number of 0 after "integer-width/*"
        rt::local!(search, UnicodeString);
        construct_from_str_2(search.raw(), c"integer-width/*".as_ptr());
        let _search = rt::guard(search);
        let mut index = skeleton.index_of(search);
        if index < 0 {
            // return 1 if cannot find it.
            return 1;
        }
        index = index.wrapping_add(search.length());
        let mut matched: i32 = 0;
        while index < skeleton.length() && skeleton.index(index) == b'0' as u16 {
            matched = matched.wrapping_add(1);
            index += 1;
        }
        rt::dcheck!(matched > 0);
        matched
    }

    /// Return true if there are fraction digits, false if not.
    /// The minimum fraction digits is the number of '0' after '.' in the skeleton
    /// The maximum fraction digits is the number of '#' after the above '0's plus
    /// the minimum fraction digits.
    /// For example, as skeleton “.000#### rounding-mode-half-up”
    ///                            123
    ///                               4567
    /// Set The minimum as 3 and maximum as 7.
    /// We also treat the following  special cases as both minimum and maximum are 0
    /// while there are no . in the skeleton:
    /// 1. While there are "precision-integer" in the skeleton.
    /// 2. While there are "precision-increment/" in the skeleton but no . after it.
    /// Examples:
    /// "currency/JPY precision-integer rounding-mode-half-up"
    /// "precision-increment/2 rounding-mode-half-up"
    pub unsafe fn fraction_digits_from_skeleton(
        skeleton: Ptr<UnicodeString>,
        minimum: Ptr<i32>,
        maximum: Ptr<i32>,
    ) -> bool {
        let mut index: i32 = {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c".".as_ptr());
                t.live()
            })
        };
        if index < 0 {
            // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#precision
            // Note that the stem . is considered valid and is equivalent to
            // precision-integer.
            // Also, if there are "precision-increment/" but no "." we consider both
            // minimum and maximum fraction digits as 0.
            if {
                rt::temp!(t, UnicodeString);
                skeleton.index_of({
                    construct_from_str_2(t.p().raw(), c"precision-integer".as_ptr());
                    t.live()
                }) >= 0
                    || {
                        rt::temp!(t_2, UnicodeString);
                        skeleton.index_of({
                            construct_from_str_2(t_2.p().raw(), c"precision-increment/".as_ptr());
                            t_2.live()
                        }) >= 0
                    }
            } {
                *maximum.m() = 0;
                *minimum.m() = 0;
                return true;
            }
            return false;
        }
        *minimum.m() = 0;
        index = index.wrapping_add(1); // skip the '.'
        while index < skeleton.length() && is_decimal_digit(skeleton.index(index) as u32) {
            *minimum.m() = (*minimum).wrapping_add(1);
            index += 1;
        }
        *maximum.m() = *minimum;
        while index < skeleton.length() && skeleton.index(index) == b'#' as u16 {
            *maximum.m() = (*maximum).wrapping_add(1);
            index += 1;
        }
        true
    }

    /// Return true if there are significant digits, false if not.
    /// The minimum significant digits is the number of '@' in the skeleton
    /// The maximum significant digits is the number of '#' after these '@'s plus
    /// the minimum significant digits.
    /// Ex: Skeleton as "@@@@@####### rounding-mode-half-up"
    ///                  12345
    ///                       6789012
    /// Set The minimum as 5 and maximum as 12.
    pub unsafe fn significant_digits_from_skeleton(
        skeleton: Ptr<UnicodeString>,
        minimum: Ptr<i32>,
        maximum: Ptr<i32>,
    ) -> bool {
        let mut index: i32 = {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"@".as_ptr());
                t.live()
            })
        };
        if index < 0 {
            return false;
        }
        *minimum.m() = 1;
        index = index.wrapping_add(1); // skip the first '@'
        while index < skeleton.length() && skeleton.index(index) == b'@' as u16 {
            *minimum.m() = (*minimum).wrapping_add(1);
            index += 1;
        }
        *maximum.m() = *minimum;
        while index < skeleton.length() && skeleton.index(index) == b'#' as u16 {
            *maximum.m() = (*maximum).wrapping_add(1);
            index += 1;
        }
        true
    }
}

/// Ex: percent .### rounding-mode-half-up
/// Special case for "percent"
/// Ex: "unit/milliliter-per-acre .### rounding-mode-half-up"
/// should return "milliliter-per-acre".
/// Ex: "unit/year .### rounding-mode-half-up" should return
/// "year".
pub unsafe fn unit_from_skeleton(ret: Ptr<string>, skeleton: Ptr<UnicodeString>) {
    rt::scoped!(string, str_ = string::new());
    str_.assign_str_str_2(skeleton.to_utf8_string(str_.p()));
    let mut begin = str_.find_string_view(*UNIT_FROM_SKELETON_SEARCH.p(), 0);
    if begin == usize::MAX {
        // Special case for "percent".
        if str_.find_str(c"percent".p(), 0) != usize::MAX {
            *ret.m() = string::with_value(c"percent".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    // Ex:
    // "unit/acre .### rounding-mode-half-up"
    //       b
    // Ex:
    // "unit/milliliter-per-acre .### rounding-mode-half-up"
    //       b
    begin = begin.wrapping_add(5);
    if begin == usize::MAX {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    // Find the end of the subtype.
    let mut end = str_.find_2(b' ' as i8, begin);
    // Ex:
    // "unit/acre .### rounding-mode-half-up"
    //       b   e
    // Ex:
    // "unit/milliliter-per-acre .### rounding-mode-half-up"
    //       b                  e
    if end == usize::MAX {
        end = str_.size();
    }
    str_.substr(ret, begin, end.wrapping_sub(begin));
}

pub static UNIT_FROM_SKELETON_SEARCH: rt::Const<string_view> = rt::Const::new(string_view::of(c"unit/"));

pub unsafe fn style_from_skeleton(skeleton: Ptr<UnicodeString>) -> Style {
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"currency/".as_ptr());
            t.live()
        }) >= 0
    } {
        return Style::CURRENCY;
    }
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"percent".as_ptr());
            t.live()
        }) >= 0
    } {
        // percent precision-integer rounding-mode-half-up scale/100
        if {
            rt::temp!(t, UnicodeString);
            skeleton.index_of({
                construct_from_str_2(t.p().raw(), c"scale/100".as_ptr());
                t.live()
            }) >= 0
        } {
            return Style::PERCENT;
        } else {
            return Style::UNIT;
        }
    }
    // Before ICU68: "measure-unit/", since ICU68 "unit/"
    if {
        rt::temp!(t, UnicodeString);
        skeleton.index_of({
            construct_from_str_2(t.p().raw(), c"unit/".as_ptr());
            t.live()
        }) >= 0
    } {
        return Style::UNIT;
    }
    Style::DECIMAL
}

impl JSNumberFormat {
    pub unsafe fn set_digit_options_to_formatter(
        ret: Ptr<UnlocalizedNumberFormatter>,
        settings: Ptr<UnlocalizedNumberFormatter>,
        digit_options: Ptr<NumberFormatDigitOptions>,
    ) {
        rt::local!(result, UnlocalizedNumberFormatter);
        rounding_mode(
            result.raw(),
            settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
            to_u_number_format_rounding_mode(digit_options.rounding_mode),
        );
        let _result = rt::guard(result);
        if digit_options.minimum_integer_digits > 1 {
            let mut t: IntegerWidth = rt::same_bytes(zero_fill_to(digit_options.minimum_integer_digits));
            rt::temp!(t_2, UnlocalizedNumberFormatter);
            integer_width_2(
                t_2.p().raw(),
                result.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                t.p().raw(),
            );
            assign_move_unlocalized_number_formatter(result.raw(), t_2.live().raw());
        }
        let mut precision: Precision = rt::same_bytes(unlimited());
        let mut relaxed = false;
        let on = digit_options.rounding_type;
        match on {
            RoundingType::SignificantDigits => {
                precision = rt::same_bytes(min_max_significant_digits(
                    digit_options.minimum_significant_digits,
                    digit_options.maximum_significant_digits,
                ));
            }
            RoundingType::FractionDigits => {
                precision = rt::same_bytes::<_, FractionPrecision>(min_max_fraction(
                    digit_options.minimum_fraction_digits,
                    digit_options.maximum_fraction_digits,
                ))
                .base;
            }
            RoundingType::MorePrecision | RoundingType::LessPrecision => {
                if on == RoundingType::MorePrecision {
                    relaxed = true;
                }
                precision = rt::same_bytes(with_significant_digits(
                    Ptr::to(&mut rt::same_bytes::<_, FractionPrecision>(min_max_fraction(
                        digit_options.minimum_fraction_digits,
                        digit_options.maximum_fraction_digits,
                    )))
                    .raw(),
                    digit_options.minimum_significant_digits,
                    digit_options.maximum_significant_digits,
                    if relaxed { UNUM_ROUNDING_PRIORITY_RELAXED } else { UNUM_ROUNDING_PRIORITY_STRICT },
                ));
            }
        }
        if digit_options.rounding_increment != 1 {
            precision = rt::same_bytes(with_min_fraction(
                Ptr::to(&mut rt::same_bytes::<_, IncrementPrecision>(increment_exact(
                    digit_options.rounding_increment as usize,
                    digit_options.maximum_fraction_digits.wrapping_neg() as i16,
                )))
                .raw(),
                digit_options.minimum_fraction_digits,
            ));
        }
        if matches!(digit_options.trailing_zero_display, TrailingZeroDisplay::StripIfInteger) {
            precision = rt::same_bytes(trailing_zero_display(precision.p().raw(), UNUM_TRAILING_ZERO_HIDE_IF_WHOLE));
        }
        precision_2(
            ret.raw(),
            result.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
            precision.p().raw(),
        );
    }

    /// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, number_format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = isolate.factory();
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            fmt = number_format.icu_number_formatter().ptr_localized_number_formatter()
        );
        rt::local!(skeleton, UnicodeString);
        to_skeleton(
            skeleton.raw(),
            fmt.arrow().raw() as *const NumberFormatterSettings<LocalizedNumberFormatter>,
            status.p().raw(),
        );
        let _skeleton = rt::guard(skeleton);
        rt::dcheck!(u_success(status) != 0);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = <DirectHandle<String>>::with_object(number_format.locale(), isolate);
        rt::object!(UnicodeString, numbering_system_ustr = Self::numbering_system_from_skeleton(skeleton));
        // 5. For each row of Table 4, except the header row, in table order, do
        // Table 4: Resolved Options of NumberFormat Instances
        //  Internal Slot                    Property
        //    [[Locale]]                      "locale"
        //    [[NumberingSystem]]             "numberingSystem"
        //    [[Style]]                       "style"
        //    [[Currency]]                    "currency"
        //    [[CurrencyDisplay]]             "currencyDisplay"
        //    [[CurrencySign]]                "currencySign"
        //    [[Unit]]                        "unit"
        //    [[UnitDisplay]]                 "unitDisplay"
        //    [[MinimumIntegerDigits]]        "minimumIntegerDigits"
        //    [[MinimumFractionDigits]]       "minimumFractionDigits"
        //    [[MaximumFractionDigits]]       "maximumFractionDigits"
        //    [[MinimumSignificantDigits]]    "minimumSignificantDigits"
        //    [[MaximumSignificantDigits]]    "maximumSignificantDigits"
        //    [[UseGrouping]]                 "useGrouping"
        //    [[Notation]]                    "notation"
        //    [[CompactDisplay]]              "compactDisplay"
        //    [[SignDisplay]]                 "signDisplay"
        //    [[rounding_increment]]           "roundingIncrement"
        //    [[RoundingMode]]                "roundingMode"
        //    [[ComputedRoundingPriority]]    "roundingPriority"
        //    [[TrailingZeroDisplay]]         "trailingZeroDisplay"

        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.locale_string()), DirectHandle::from_direct_handle(locale), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, options, factory->locale_string(), locale, Just(kDontThrow)) .FromJust()");
        let mut numbering_system_string = <DirectHandle<String>>::new();
        check!(
            Intl::to_string(isolate, numbering_system_ustr).to_handle_direct_handle(numbering_system_string.p()),
            c"Intl::ToString(isolate, numberingSystem_ustr) .ToHandle(&numberingSystem_string)"
        );
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.numbering_system_string()), DirectHandle::from_direct_handle(numbering_system_string), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, options, factory->numberingSystem_string(), numberingSystem_string, Just(kDontThrow)) .FromJust()");
        let style = style_from_skeleton(skeleton);
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.style_string()), DirectHandle::from_direct_handle(style_as_string(isolate, style)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->style_string(), StyleAsString(isolate, style), Just(kDontThrow)) .FromJust()");
        rt::object!(UnicodeString, currency_ustr = currency_from_skeleton(skeleton));
        if currency_ustr.is_empty() == 0 {
            let mut currency_string = <DirectHandle<String>>::new();
            check!(
                Intl::to_string(isolate, currency_ustr).to_handle_direct_handle(currency_string.p()),
                c"Intl::ToString(isolate, currency_ustr).ToHandle(&currency_string)"
            );
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.currency_string()), DirectHandle::from_direct_handle(currency_string), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, options, factory->currency_string(), currency_string, Just(kDontThrow)) .FromJust()");
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.currency_display_string()), DirectHandle::from_direct_handle(currency_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->currencyDisplay_string(), CurrencyDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.currency_sign_string()), DirectHandle::from_direct_handle(currency_sign_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->currencySign_string(), CurrencySignString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        if matches!(style, Style::UNIT) {
            rt::object!(string, unit = unit_from_skeleton(skeleton));
            if !unit.empty() {
                check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.unit_string()), DirectHandle::from_handle_string(isolate.factory().new_string_from_ascii_checked(unit.c_str(), AllocationType::Young)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->unit_string(), isolate->factory()->NewStringFromAsciiChecked(unit.c_str()), Just(kDontThrow)) .FromJust()");
            }
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.unit_display_string()), DirectHandle::from_direct_handle(unit_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->unitDisplay_string(), UnitDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.minimum_integer_digits_string()), DirectHandle::from_handle_number(factory.new_number_from_int(Self::minimum_integer_digits_from_skeleton(skeleton))), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumIntegerDigits_string(), factory->NewNumberFromInt(MinimumIntegerDigitsFromSkeleton(skeleton)), Just(kDontThrow)) .FromJust()");
        let mut mnsd: i32 = 0;
        let mut mxsd: i32 = 0;
        let mut mnfd: i32 = 0;
        let mut mxfd: i32 = 0;
        if Self::fraction_digits_from_skeleton(skeleton, mnfd.p(), mxfd.p()) {
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.minimum_fraction_digits_string()), DirectHandle::from_handle_number(factory.new_number_from_int(mnfd)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumFractionDigits_string(), factory->NewNumberFromInt(mnfd), Just(kDontThrow)) .FromJust()");
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.maximum_fraction_digits_string()), DirectHandle::from_handle_number(factory.new_number_from_int(mxfd)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->maximumFractionDigits_string(), factory->NewNumberFromInt(mxfd), Just(kDontThrow)) .FromJust()");
        }
        if Self::significant_digits_from_skeleton(skeleton, mnsd.p(), mxsd.p()) {
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.minimum_significant_digits_string()), DirectHandle::from_handle_number(factory.new_number_from_int(mnsd)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumSignificantDigits_string(), factory->NewNumberFromInt(mnsd), Just(kDontThrow)) .FromJust()");
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.maximum_significant_digits_string()), DirectHandle::from_handle_number(factory.new_number_from_int(mxsd)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->maximumSignificantDigits_string(), factory->NewNumberFromInt(mxsd), Just(kDontThrow)) .FromJust()");
        }
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.use_grouping_string()), use_grouping_from_skeleton(isolate, skeleton), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->useGrouping_string(), UseGroupingFromSkeleton(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        let notation = Intl::notation_from_skeleton(skeleton);
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.notation_string()), DirectHandle::from_direct_handle(Intl::notation_as_string(isolate, notation)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
        // Only output compactDisplay when notation is compact.
        if matches!(notation, IntlNotation::COMPACT) {
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.compact_display_string()), DirectHandle::from_direct_handle(Intl::compact_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.sign_display_string()), DirectHandle::from_direct_handle(sign_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->signDisplay_string(), SignDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.rounding_increment_string()), Self::rounding_increment(isolate, skeleton), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.rounding_mode_string()), DirectHandle::from_direct_handle(Self::rounding_mode_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.rounding_priority_string()), DirectHandle::from_direct_handle(Self::rounding_priority_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(options), DirectHandle::from_handle_internalized_string(factory.trailing_zero_display_string()), DirectHandle::from_direct_handle(Self::trailing_zero_display_string(isolate, skeleton)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        options
    }

    /// https://tc39.es/ecma402/#sec-unwrapnumberformat
    pub unsafe fn unwrap_number_format(
        isolate: Ptr<Isolate>,
        format_holder: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        // old code copy from NumberFormat::Unwrap that has no spec comment and
        // compiled but fail unit tests.
        let native_context = <DirectHandle<Context>>::with_object(
            <Tagged<Context>>::from_tagged(isolate.context().native_context()),
            isolate,
        );
        let constructor = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(native_context.intl_number_format_function()),
            isolate,
        );
        let mut object = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            object.p(),
            Intl::legacy_unwrap_receiver(
                isolate,
                format_holder,
                constructor,
                is_js_number_format_heap_object(format_holder.deref().base)
            )
        );
        // 4. If ... or nf does not have an [[InitializedNumberFormat]] internal slot,
        // then
        if !is_js_number_format(object.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_2_args_js_receiver_direct_handle(
                    MessageTemplate::IncompatibleMethodReceiver,
                    isolate.factory().new_string_from_ascii_checked(c"UnwrapNumberFormat".p(), AllocationType::Young),
                    format_holder
                )
            );
        }
        // 5. Return nf.
        MaybeDirectHandle::from_direct_handle(cast::<Self, Object, _, DirectHandle<Self>>(object))
    }

    /// https://tc39.es/ecma402/#sec-initializenumberformat
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(options.p(), coerce_options_to_object(isolate, options_obj, service));
        // 3. Let opt be a new Record.
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = maybe_locale_matcher.from_just();
        rt::scoped!(string, numbering_system_str = string::new());
        // 6. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        let maybe_numbering_system =
            Intl::get_numbering_system_isolate(isolate, options, service, numbering_system_str.p());
        // 7. If _numberingSystem_ is not *undefined*, then
        // 8. If _numberingSystem_ does not match the
        //    `(3*8alphanum) *("-" (3*8alphanum))` sequence, throw a *range_error*
        //     exception.
        maybe_return!(maybe_numbering_system, MaybeDirectHandle::<Self>::new());
        // 9. Let localeData be %NumberFormat%.[[LocaleData]].
        // 10. Let r be ResolveLocale(%NumberFormat%.[[AvailableLocales]],
        // requestedLocales, opt,  %NumberFormat%.[[RelevantExtensionKeys]],
        // localeData).
        rt::object!(r = ResolvedLocale::construct());
        if {
            let a = Self::get_available_locales();
            rt::scoped!([string; 1], t = [string::with_value(c"nu".p(), rt::zeroed!(allocator<i8>))]);
            rt::object!(
                t_2 = SetStringString::construct_with_il_string(
                    initializer_list::<string>::of(t.p().raw()),
                    rt::zeroed!(less<string>)
                )
            );
            rt::object!(
                Maybe<ResolvedLocale>,
                t_3 = Intl::resolve_locale(isolate, a, requested_locales.p(), matcher, t_2)
            );
            !t_3.to_resolved_locale(r)
        } {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        let mut status = U_ZERO_ERROR;
        if maybe_numbering_system.from_just() {
            let nu_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"nu\0")));
            if ne(nu_extension_it, r.extensions.end_mut_2())
                && !eq(nu_extension_it.second.p(), numbering_system_str.p())
                && Intl::is_valid_numbering_system(numbering_system_str.p())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"nu".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        }
        // 9. Set numberFormat.[[Locale]] to r.[[locale]].
        rt::object!(Maybe<string>, maybe_locale_str = Intl::to_language_tag(icu_locale));
        if maybe_locale_str.is_empty_2() {
            return MaybeDirectHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, string);
            <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(
                    ({
                        maybe_locale_str.from_just_string_basic_string(t.p());
                        t.live()
                    })
                    .c_str(),
                    AllocationType::Young,
                ),
            )
        };
        if maybe_numbering_system.from_just() && Intl::is_valid_numbering_system(numbering_system_str.p()) {
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"nu".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_string(numbering_system_str.p())),
                status.p().raw(),
            );
            rt::dcheck!(u_success(status) != 0);
        }
        rt::object!(string, numbering_system = Intl::get_numbering_system(icu_locale));
        // 11. Let dataLocale be r.[[dataLocale]].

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
        // For 'latn' numbering system, skip the adoptSymbols which would cause
        // 10.1%-13.7% of regression of JSTests/Intl-NewIntlNumberFormat
        // See crbug/1052751 so we skip calling adoptSymbols and depending on the
        // default instead.
        if !numbering_system.empty() && !eq_str(numbering_system, c"latn".p()) {
            rt::temp!(t, UnlocalizedNumberFormatter);
            adopt_symbols_2(
                t.p().raw(),
                settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                create_instance_by_name(numbering_system.c_str().raw(), status.p().raw()),
            );
            assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
        }
        // ==== Start SetNumberFormatUnitOptions ====
        // 3. Let style be ? GetOption(options, "style", "string",  « "decimal",
        // "percent", "currency", "unit" », "decimal").

        let maybe_style = get_string_option_string_view::<Style>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().style_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                string_view::of(c"decimal"),
                string_view::of(c"percent"),
                string_view::of(c"currency"),
                string_view::of(c"unit"),
            ])))),
            span::from_array(Ptr::to(&mut array::<Style, 4> {
                __elems: [Style::DECIMAL, Style::PERCENT, Style::CURRENCY, Style::UNIT],
            })),
            optional_2::from_value(Style::DECIMAL),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style = maybe_style.from_just();
        // 4. Set intlObj.[[Style]] to style.

        // 5. Let currency be ? GetOption(options, "currency", "string", undefined,
        // undefined).
        let mut currency_str = <DirectHandle<String>>::new();
        let found_currency = get_string_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().currency_string()),
            service,
            currency_str.p(),
        );
        maybe_return!(found_currency, MaybeDirectHandle::<Self>::new());
        rt::scoped!(string, currency = string::new());
        // 6. If currency is not undefined, then
        if found_currency.from_just() {
            {
                rt::object!(string, t = currency_str.to_std_string());
                currency.assign_move(t);
            }
            // 6. a. If the result of IsWellFormedCurrencyCode(currency) is false,
            // throw a range_error exception.
            if !is_well_formed_currency_code(currency.p()) {
                throw_new_error!(
                    isolate,
                    new_range_error_with_2_args_string_direct_handle_string(
                        MessageTemplate::Invalid,
                        factory.new_string_from_static_chars::<14>(
                            Ptr::new(rt::literal(b"currency code\0")),
                            AllocationType::Young
                        ),
                        currency_str
                    )
                );
            }
        } else {
            // 7. If style is "currency" and currency is undefined, throw a TypeError
            // exception.
            if matches!(style, Style::CURRENCY) {
                throw_new_error!(isolate, new_type_error(MessageTemplate::CurrencyCode));
            }
        }
        // 8. Let currencyDisplay be ? GetOption(options, "currencyDisplay",
        // "string", « "code",  "symbol", "name", "narrowSymbol" », "symbol").
        let maybe_currency_display = get_string_option_string_view::<CurrencyDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().currency_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                string_view::of(c"code"),
                string_view::of(c"symbol"),
                string_view::of(c"name"),
                string_view::of(c"narrowSymbol"),
            ])))),
            span::from_array(Ptr::to(&mut array::<CurrencyDisplay, 4> {
                __elems: [
                    CurrencyDisplay::CODE,
                    CurrencyDisplay::SYMBOL,
                    CurrencyDisplay::NAME,
                    CurrencyDisplay::NARROW_SYMBOL,
                ],
            })),
            optional_2::from_value(CurrencyDisplay::SYMBOL),
        );
        maybe_return!(maybe_currency_display, MaybeDirectHandle::<Self>::new());
        let currency_display = maybe_currency_display.from_just();
        // 9. Let currencySign be ? GetOption(options, "currencySign", "string", «
        // "standard",  "accounting" », "standard").
        let maybe_currency_sign = get_string_option_string_view::<CurrencySign>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().currency_sign_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"standard"),
                string_view::of(c"accounting"),
            ])))),
            span::from_array(Ptr::to(&mut array::<CurrencySign, 2> {
                __elems: [CurrencySign::STANDARD, CurrencySign::ACCOUNTING],
            })),
            optional_2::from_value(CurrencySign::STANDARD),
        );
        maybe_return!(maybe_currency_sign, MaybeDirectHandle::<Self>::new());
        let currency_sign = maybe_currency_sign.from_just();
        // 10. Let unit be ? GetOption(options, "unit", "string", undefined,
        // undefined).
        let mut unit_str = <DirectHandle<String>>::new();
        let found_unit = get_string_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().unit_string()),
            service,
            unit_str.p(),
        );
        maybe_return!(found_unit, MaybeDirectHandle::<Self>::new());
        rt::object!(unit_pair = pair::<MeasureUnit, MeasureUnit>::construct());
        // 11. If unit is not undefined, then
        if found_unit.from_just() {
            rt::object!(string, unit_stdstr = unit_str.to_std_string());
            // 11.a If the result of is_well_formed_unit_identifier(unit) is false, throw a
            // range_error exception.
            rt::object!(
                Maybe<pair<MeasureUnit, MeasureUnit>>,
                maybe_wellformed_unit = is_well_formed_unit_identifier(isolate, unit_stdstr.to_basic_string_view())
            );
            if maybe_wellformed_unit.is_nothing_2() {
                throw_new_error!(
                    isolate,
                    new_range_error_with_2_args_string_direct_handle_string(
                        MessageTemplate::InvalidUnit,
                        factory.new_string_from_ascii_checked(service, AllocationType::Young),
                        unit_str
                    )
                );
            }
            rt::object!(pair<MeasureUnit, MeasureUnit>, t = maybe_wellformed_unit.from_just_measure_unit());
            unit_pair.assign_move_measure_unit(t);
        } else {
            // 12. If style is "unit" and unit is undefined, throw a TypeError
            // exception.
            if matches!(style, Style::UNIT) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_2_args_internalized_string_string(
                        MessageTemplate::InvalidUnit,
                        factory.new_string_from_ascii_checked(service, AllocationType::Young),
                        factory.empty_string()
                    )
                );
            }
        }
        // 13. Let unitDisplay be ? GetOption(options, "unitDisplay", "string", «
        // "short", "narrow", "long" »,  "short").
        let maybe_unit_display = get_string_option_string_view::<UnitDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().unit_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"short"),
                string_view::of(c"narrow"),
                string_view::of(c"long"),
            ])))),
            span::from_array(Ptr::to(&mut array::<UnitDisplay, 3> {
                __elems: [UnitDisplay::SHORT, UnitDisplay::NARROW, UnitDisplay::LONG],
            })),
            optional_2::from_value(UnitDisplay::SHORT),
        );
        maybe_return!(maybe_unit_display, MaybeDirectHandle::<Self>::new());
        let unit_display = maybe_unit_display.from_just();
        // 14. If style is "currency", then
        rt::object!(currency_ustr = UnicodeString::construct());
        if matches!(style, Style::CURRENCY) {
            // 14.a. If currency is undefined, throw a type_error exception.
            if !found_currency.from_just() {
                throw_new_error!(isolate, new_type_error(MessageTemplate::CurrencyCode));
            }
            // 14.a. Let currency be the result of converting currency to upper case as
            //    specified in 6.1
            transform(currency.begin_mut(), currency.end_mut(), currency.begin_mut(), Some(toupper));
            {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p().raw(), currency.c_str().raw());
                assign_move_unicode_string(currency_ustr.raw(), t.live().raw());
            }
            // 14.b. Set numberFormat.[[Currency]] to currency.
            if currency_ustr.is_empty() == 0 {
                let mut currency_string = <DirectHandle<String>>::new();
                if !Intl::to_string(isolate, currency_ustr).to_direct_handle_direct_handle_ptr(currency_string.p()) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                {
                    rt::scoped!(ConstChar16Ptr, t = ConstChar16Ptr::new(currency_ustr.get_buffer()));
                    rt::temp!(t_2, CurrencyUnit);
                    construct_with_iso_code(t_2.p().raw(), t.p().raw(), status.p().raw());
                    rt::temp!(t_3, UnlocalizedNumberFormatter);
                    unit_2(
                        t_3.p().raw(),
                        settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        t_2.live().raw() as *const MeasureUnit,
                    );
                    assign_move_unlocalized_number_formatter(settings.raw(), t_3.live().raw());
                }
                rt::dcheck!(u_success(status) != 0);
                // 14.c Set intlObj.[[CurrencyDisplay]] to currencyDisplay.
                // The default unitWidth is SHORT in ICU and that mapped from
                // Symbol so we can skip the setting for optimization.
                if !matches!(currency_display, CurrencyDisplay::SYMBOL) {
                    rt::temp!(t, UnlocalizedNumberFormatter);
                    unit_width(
                        t.p().raw(),
                        settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        to_u_number_unit_width(currency_display),
                    );
                    assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
                }
                rt::dcheck!(u_success(status) != 0);
            }
        }
        // 15. If style is "unit", then
        if matches!(style, Style::UNIT) {
            // Track newer style "unit".
            isolate.count_usage(UseCounterFeature::NumberFormatStyleUnit);
            rt::local!(none, MeasureUnit);
            construct_8(none.raw());
            let _none = rt::guard(none);
            // 13.b Set intlObj.[[Unit]] to unit.
            if unit_pair.first.ne(none.cast()) {
                rt::temp!(t, UnlocalizedNumberFormatter);
                unit_2(
                    t.p().raw(),
                    settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    unit_pair.first.p().raw(),
                );
                assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
            }
            if unit_pair.second.ne(none.cast()) {
                rt::temp!(t, UnlocalizedNumberFormatter);
                per_unit(
                    t.p().raw(),
                    settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    unit_pair.second.p().raw(),
                );
                assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
            }
            // The default unitWidth is SHORT in ICU and that mapped from
            // Symbol so we can skip the setting for optimization.
            if !matches!(unit_display, UnitDisplay::SHORT) {
                rt::temp!(t, UnlocalizedNumberFormatter);
                unit_width(
                    t.p().raw(),
                    settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    to_u_number_unit_width_unit_display(unit_display),
                );
                assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
            }
        }
        // === End of SetNumberFormatUnitOptions

        if matches!(style, Style::PERCENT) {
            rt::temp!(t, MeasureUnit);
            get_percent(t.p().raw());
            rt::temp!(t_2, UnlocalizedNumberFormatter);
            unit_2(
                t_2.p().raw(),
                settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                t.live().raw(),
            );
            rt::temp!(t_3, Scale);
            rt::temp!(t_4, UnlocalizedNumberFormatter);
            scale_move(
                t_4.p().raw(),
                t_2.live().raw() as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                ({
                    power_of_ten(t_3.p().raw(), 2);
                    t_3.live()
                })
                .raw(),
            );
            assign_move_unlocalized_number_formatter(settings.raw(), t_4.live().raw());
        }
        let mut notation = IntlNotation::STANDARD;
        // xx. Let notation be ? GetOption(options, "notation", "string", «
        // "standard", "scientific",  "engineering", "compact" », "standard").
        assign_return_on_exception!(
            notation.p(),
            get_string_option_string_view::<IntlNotation>(
                isolate,
                options,
                DirectHandle::from_handle_internalized_string(isolate.factory().notation_string()),
                service,
                span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                    string_view::of(c"standard"),
                    string_view::of(c"scientific"),
                    string_view::of(c"engineering"),
                    string_view::of(c"compact")
                ])))),
                span::from_array(Ptr::to(&mut array::<IntlNotation, 4> {
                    __elems: [
                        IntlNotation::STANDARD,
                        IntlNotation::SCIENTIFIC,
                        IntlNotation::ENGINEERING,
                        IntlNotation::COMPACT
                    ]
                })),
                optional_2::from_value(IntlNotation::STANDARD)
            )
        );
        // xx. Set numberFormat.[[Notation]] to notation.

        // xx. If style is *"currency"* and *"notation"* is *"standard"*, then
        let mnfd_default: i32;
        let mut mxfd_default: i32;
        if matches!(style, Style::CURRENCY) && matches!(notation, IntlNotation::STANDARD) {
            // b. Let cDigits be CurrencyDigits(currency).
            let c_digits = currency_digits(currency_ustr);
            // c. Let mnfdDefault be cDigits.
            // d. Let mxfdDefault be cDigits.
            mnfd_default = c_digits;
            mxfd_default = c_digits;
            // 17. Else,
        } else {
            // a. Let mnfdDefault be 0.
            mnfd_default = 0;
            // b. If style is "percent", then
            if matches!(style, Style::PERCENT) {
                // i. Let mxfdDefault be 0.
                mxfd_default = 0;
            } else {
                // c. Else,
                // i. Let mxfdDefault be 3.
                mxfd_default = 3;
            }
        }
        // 23. Perform ? SetNumberFormatDigitOptions(numberFormat, options,
        // mnfdDefault, mxfdDefault).
        let maybe_digit_options = Intl::set_number_format_digit_options(
            isolate,
            options,
            mnfd_default,
            mxfd_default,
            matches!(notation, IntlNotation::COMPACT),
            service,
        );
        if maybe_digit_options.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        let digit_options = maybe_digit_options.from_just_2();
        // 13. If roundingIncrement is not 1, set mxfdDefault to mnfdDefault.
        if digit_options.rounding_increment != 1 {
            mxfd_default = mnfd_default;
        }
        // 14. Set intlObj.[[RoundingIncrement]] to roundingIncrement.

        // 15. Set intlObj.[[RoundingMode]] to roundingMode.

        // 16. Set intlObj.[[TrailingZeroDisplay]] to trailingZeroDisplay.
        {
            rt::object!(
                UnlocalizedNumberFormatter,
                t = Self::set_digit_options_to_formatter(settings, digit_options.p())
            );
            assign_move_unlocalized_number_formatter(settings.raw(), t.raw());
        }
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = get_string_option_string_view::<CompactDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().compact_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"short"),
                string_view::of(c"long"),
            ])))),
            span::from_array(Ptr::to(&mut array::<CompactDisplay, 2> {
                __elems: [CompactDisplay::SHORT, CompactDisplay::LONG],
            })),
            optional_2::from_value(CompactDisplay::SHORT),
        );
        maybe_return!(maybe_compact_display, MaybeDirectHandle::<Self>::new());
        let compact_display = maybe_compact_display.from_just();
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
        // 28. Let defaultUseGrouping be "auto".
        let mut default_use_grouping = UseGrouping::AUTO;
        // 29. If notation is "compact", then
        if matches!(notation, IntlNotation::COMPACT) {
            // a. Set numberFormat.[[CompactDisplay]] to compactDisplay.
            // Done in above together
            // b. Set defaultUseGrouping to "min2".
            default_use_grouping = UseGrouping::MIN2;
        }
        // 30. Let useGrouping be ? GetStringOrBooleanOption(options, "useGrouping",
        // « "min2", "auto", "always" », "always", false, defaultUseGrouping).
        let maybe_use_grouping = get_string_or_boolean_option(
            isolate,
            options,
            c"useGrouping".p(),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"min2"),
                string_view::of(c"auto"),
                string_view::of(c"always"),
            ])))),
            span::from_array(Ptr::to(&mut array::<UseGrouping, 3> {
                __elems: [UseGrouping::MIN2, UseGrouping::AUTO, UseGrouping::ALWAYS],
            })),
            /* trueValue */ UseGrouping::ALWAYS,
            /* falseValue */ UseGrouping::OFF,
            default_use_grouping,
        ); // fallbackValue
        maybe_return!(maybe_use_grouping, MaybeDirectHandle::<Self>::new());
        let use_grouping = maybe_use_grouping.from_just();
        // 31. Set numberFormat.[[UseGrouping]] to useGrouping.
        if !matches!(use_grouping, UseGrouping::AUTO) {
            rt::temp!(t, UnlocalizedNumberFormatter);
            grouping_2(
                t.p().raw(),
                settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                to_u_number_grouping_strategy(use_grouping),
            );
            assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
        }
        // 32. Let signDisplay be ? GetOption(options, "signDisplay", "string", «
        // "auto", "never", "always",  "exceptZero", "negative" », "auto").
        let maybe_sign_display = get_string_option_string_view::<SignDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().sign_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_5::<string_view>(Ptr::to(&mut [
                string_view::of(c"auto"),
                string_view::of(c"never"),
                string_view::of(c"always"),
                string_view::of(c"exceptZero"),
                string_view::of(c"negative"),
            ])))),
            span::from_array(Ptr::to(&mut array::<SignDisplay, 5> {
                __elems: [
                    SignDisplay::AUTO,
                    SignDisplay::NEVER,
                    SignDisplay::ALWAYS,
                    SignDisplay::EXCEPT_ZERO,
                    SignDisplay::NEGATIVE,
                ],
            })),
            optional_2::from_value(SignDisplay::AUTO),
        );
        maybe_return!(maybe_sign_display, MaybeDirectHandle::<Self>::new());
        let sign_display = maybe_sign_display.from_just();
        // 33. Set numberFormat.[[SignDisplay]] to signDisplay.
        // The default sign in ICU is UNUM_SIGN_AUTO which is mapped from
        // SignDisplay::AUTO and CurrencySign::STANDARD so we can skip setting
        // under that values for optimization.
        if !matches!(sign_display, SignDisplay::AUTO) || !matches!(currency_sign, CurrencySign::STANDARD) {
            rt::temp!(t, UnlocalizedNumberFormatter);
            sign_2(
                t.p().raw(),
                settings.raw() as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                to_u_number_sign_display(sign_display, currency_sign),
            );
            assign_move_unlocalized_number_formatter(settings.raw(), t.live().raw());
        }
        // 25. Let dataLocaleData be localeData.[[<dataLocale>]].
        //
        // 26. Let patterns be dataLocaleData.[[patterns]].
        //
        // 27. Assert: patterns is a record (see 11.3.3).
        //
        // 28. Let stylePatterns be patterns.[[<style>]].
        //
        // 29. Set numberFormat.[[PositivePattern]] to
        // stylePatterns.[[positivePattern]].
        //
        // 30. Set numberFormat.[[NegativePattern]] to
        // stylePatterns.[[negativePattern]].
        //
        rt::local!(fmt, LocalizedNumberFormatter);
        locale(fmt.raw(), settings.raw(), icu_locale.raw());
        let _fmt = rt::guard(fmt);
        let managed_number_formatter =
            Managed::<LocalizedNumberFormatter>::from(isolate, 0, make_shared_with_arg(fmt), AllocationType::Young);
        // Now all properties are ready, so we can allocate the result object.
        let number_format = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        number_format.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        number_format
            .set_icu_number_formatter(managed_number_formatter.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        number_format.set_bound_format(
            TaggedUnion::from_tagged(factory.undefined_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 31. Return numberFormat.
        MaybeDirectHandle::from_direct_handle(number_format)
    }
}

/// TODO(567827593): Remove once fixed in ICU.
pub const MAX_ICU_FORMATTED_DIGITS: u32 = 999_000;

pub unsafe fn exceeds_max_icu_formatted_digits(string: DirectHandle<String>) -> bool {
    string.length() > MAX_ICU_FORMATTED_DIGITS
}

pub unsafe fn signed_string_length_direct_handle(string: DirectHandle<String>) -> i32 {
    let unsigned_length = string.length();
    let _cmp = unsigned_length <= String::MAX_LENGTH;
    rt::check!(_cmp, v8_fatal, c"unsigned_length <= String::kMaxLength");
    unsigned_length as i32
}

pub unsafe fn signed_string_length_handle(string: Handle_2<String>) -> i32 {
    let unsigned_length = string.length();
    let _cmp = unsigned_length <= String::MAX_LENGTH;
    rt::check!(_cmp, v8_fatal, c"unsigned_length <= String::kMaxLength");
    unsigned_length as i32
}

pub unsafe fn format_decimal_string(
    ret: Ptr<FormattedNumber>,
    isolate: Ptr<Isolate>,
    lfmt: Ptr<LocalizedNumberFormatter>,
    mut string: Handle_2<String>,
    status: Ptr<UErrorCode>,
) {
    string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
    if exceeds_max_icu_formatted_digits(DirectHandle::from_handle(string)) {
        *status.m() = U_ILLEGAL_ARGUMENT_ERROR;
        *ret.m() = FormattedNumber::new();
        return;
    }
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
    let length = signed_string_length_handle(string);
    if flat.is_one_byte() {
        let char_buffer = flat.to_one_byte_vector().begin().cast::<i8>();
        format_decimal(
            ret.raw(),
            lfmt.raw(),
            rt::same_bytes(StringPiece::with_offset(char_buffer, length)),
            status.raw(),
        );
        return;
    }
    rt::object!(string, converted = string.to_std_string());
    format_decimal(ret.raw(), lfmt.raw(), rt::same_bytes(StringPiece::from_string(converted)), status.raw());
}

impl IntlMathematicalValue {
    pub unsafe fn is_nan(&self) -> bool { is_nan(self.value.deref_object()) }

    pub unsafe fn to_string(&self, isolate: Ptr<Isolate>) -> MaybeHandle<String> {
        if is_number(self.value.deref_object()) {
            return MaybeHandle::from_handle(
                isolate
                    .factory()
                    .number_to_string_with_number(DirectHandle::from_handle(self.value), NumberCacheMode::Both),
            );
        }
        if is_bigint(self.value.deref_object()) {
            return BigInt::to_string(
                isolate,
                DirectHandle::from_handle(cast::<BigInt, Object, _, Handle_2<BigInt>>(self.value)),
                10,
                ShouldThrow::ThrowOnError,
            );
        }
        rt::dcheck!(is_string(self.value.deref_object()));
        MaybeHandle::from_handle(cast::<String, Object, _, Handle_2<String>>(self.value))
    }
}

pub unsafe fn icu_format_number(
    ret: Ptr<Maybe<FormattedNumber>>,
    isolate: Ptr<Isolate>,
    lfmt: Ptr<LocalizedNumberFormatter>,
    numeric_obj: Handle<Object>,
) {
    rt::scoped!(FormattedNumber, formatted = FormattedNumber::new());
    // If it is BigInt, handle it differently.
    let mut status = U_ZERO_ERROR;
    if is_bigint(numeric_obj.deref_object()) {
        let big_int = cast::<BigInt, Object, _, Handle_2<BigInt>>(numeric_obj);
        let mut big_int_string = Handle_2::<String>::new();
        if !BigInt::to_string(isolate, DirectHandle::from_handle(big_int), 10, ShouldThrow::ThrowOnError)
            .to(big_int_string.p())
        {
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if exceeds_max_icu_formatted_digits(DirectHandle::from_handle(big_int_string)) {
            throw_new_error_2!(isolate, new_type_error(MessageTemplate::IcuError), ret);
        }
        big_int_string = String::flatten_isolate_string_handle(isolate, big_int_string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = big_int_string.get_flat_content(no_gc.p()));
        let length = signed_string_length_handle(big_int_string);
        rt::dcheck!(flat.is_one_byte());
        let char_buffer = flat.to_one_byte_vector().begin().cast::<i8>();
        rt::temp!(t, FormattedNumber);
        format_decimal(
            t.p().raw(),
            lfmt.raw(),
            rt::same_bytes(StringPiece::with_offset(char_buffer, length)),
            status.p().raw(),
        );
        assign_move_formatted_number(formatted.p().raw(), t.live().raw());
    } else if is_string(numeric_obj.deref_object()) {
        // TODO(ftang) Correct the handling of string after the resolution of
        // https://github.com/tc39/proposal-intl-numberformat-v3/pull/82
        let string = <DirectHandle<String>>::from_handle(String::flatten_isolate_string_handle(
            isolate,
            cast::<String, Object, _, _>(numeric_obj),
            AllocationType::Young,
        ));
        if exceeds_max_icu_formatted_digits(string) {
            throw_new_error_2!(isolate, new_type_error(MessageTemplate::IcuError), ret);
        }
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
        let length = signed_string_length_direct_handle(string);
        if flat.is_one_byte() {
            let char_buffer = flat.to_one_byte_vector().begin().cast::<i8>();
            rt::temp!(t, FormattedNumber);
            format_decimal(
                t.p().raw(),
                lfmt.raw(),
                rt::same_bytes(StringPiece::with_offset(char_buffer, length)),
                status.p().raw(),
            );
            assign_move_formatted_number(formatted.p().raw(), t.live().raw());
        } else {
            // We may have two bytes string such as "漢 123456789".substring(2)
            // The value will be "123456789" only in ASCII range, but encoded
            // in two bytes string.
            // ICU accepts UTF8 string, so if the source is two-byte encoded,
            // copy into a UTF8 string via to_std_string.
            rt::object!(string, std_string = string.to_std_string());
            rt::temp!(t, FormattedNumber);
            format_decimal(
                t.p().raw(),
                lfmt.raw(),
                rt::same_bytes(StringPiece::from_string(std_string)),
                status.p().raw(),
            );
            assign_move_formatted_number(formatted.p().raw(), t.live().raw());
        }
    } else {
        let number: f64 = if is_nan(numeric_obj.deref_object()) {
            f64::NAN
        } else {
            Object::number_value_object(numeric_obj.deref_object())
        };
        rt::temp!(t, FormattedNumber);
        format_double(t.p().raw(), lfmt.raw(), number, status.p().raw());
        assign_move_formatted_number(formatted.p().raw(), t.live().raw());
    }
    if u_failure(status) != 0 {
        // This happen because of icu data trimming trim out "unit".
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8641
        throw_new_error_2!(isolate, new_type_error(MessageTemplate::IcuError), ret);
    }
    just_3(ret, formatted.p());
}

impl IntlMathematicalValue {
    pub unsafe fn format_numeric(
        ret: Ptr<Maybe<FormattedNumber>>,
        isolate: Ptr<Isolate>,
        lfmt: Ptr<LocalizedNumberFormatter>,
        x: Ptr<Self>,
    ) {
        if is_string(x.value.deref_object()) {
            let mut string = Handle_2::<String>::new();
            if !x.to_string(isolate).to(string.p()) {
                *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
                return;
            }
            let mut status = U_ZERO_ERROR;
            rt::object!(FormattedNumber, result = format_decimal_string(isolate, lfmt, string, status.p()));
            if u_failure(status) != 0 {
                throw_new_error_2!(isolate, new_type_error(MessageTemplate::IcuError), ret);
            }
            just_3(ret, result);
            return;
        }
        check!(
            is_number(x.value.deref_object()) || is_bigint(x.value.deref_object()),
            c"IsNumber(*x.value_) || IsBigInt(*x.value_)"
        );
        icu_format_number(ret, isolate, lfmt, x.value);
    }

    pub unsafe fn format_range(
        ret: Ptr<Maybe<FormattedNumberRange>>,
        isolate: Ptr<Isolate>,
        number_range_format: Ptr<LocalizedNumberRangeFormatter>,
        x: Ptr<Self>,
        y: Ptr<Self>,
    ) {
        rt::local!(x_formatable, Formattable);
        construct_5(x_formatable.raw());
        let _x_formatable = rt::guard(x_formatable);
        if {
            rt::object!(Maybe<Formattable>, t = x.to_formattable(isolate));
            !t.to_formattable(x_formatable)
        } {
            rt::dcheck!(isolate.has_exception());
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        rt::local!(y_formatable, Formattable);
        construct_5(y_formatable.raw());
        let _y_formatable = rt::guard(y_formatable);
        if {
            rt::object!(Maybe<Formattable>, t = y.to_formattable(isolate));
            !t.to_formattable(y_formatable)
        } {
            rt::dcheck!(isolate.has_exception());
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        let mut status = U_ZERO_ERROR;
        rt::local!(result, FormattedNumberRange);
        format_formattable_range(
            result.raw(),
            number_range_format.raw(),
            x_formatable.raw(),
            y_formatable.raw(),
            status.p().raw(),
        );
        let _result = rt::guard(result);
        if u_failure(status) != 0 {
            throw_new_error_2!(isolate, new_type_error(MessageTemplate::IcuError), ret);
        }
        just_3(ret, result);
    }
}

/// Return the index of the end of leading white space or line terminator
/// and the index of the start of trailing white space or line terminator.
pub unsafe fn find_leading_and_trailing_white_space_or_line_terminator_u8(src: Vector<u8>) -> pair<i32, i32> {
    let mut leading_end: usize = 0;
    // Find the length of leading StrWhiteSpaceChar.
    while leading_end < src.size() && is_white_space_or_line_terminator(*src.at(leading_end) as u32) {
        leading_end = leading_end.wrapping_add(1);
    }
    let mut trailing_start = src.size();
    // Find the start of the trailing StrWhiteSpaceChar
    while trailing_start > leading_end
        && is_white_space_or_line_terminator(*src.at(trailing_start.wrapping_sub(1)) as u32)
    {
        trailing_start = trailing_start.wrapping_sub(1);
    }
    pair::<i32, i32>::from_pair_usize(make_pair::<Ptr<usize>, Ptr<usize>, _, _, _, _>(leading_end, trailing_start))
}

pub unsafe fn find_leading_and_trailing_white_space_or_line_terminator_u16(src: Vector<u16>) -> pair<i32, i32> {
    let mut leading_end: usize = 0;
    // Find the length of leading StrWhiteSpaceChar.
    while leading_end < src.size() && is_white_space_or_line_terminator(*src.at(leading_end) as u32) {
        leading_end = leading_end.wrapping_add(1);
    }
    let mut trailing_start = src.size();
    // Find the start of the trailing StrWhiteSpaceChar
    while trailing_start > leading_end
        && is_white_space_or_line_terminator(*src.at(trailing_start.wrapping_sub(1)) as u32)
    {
        trailing_start = trailing_start.wrapping_sub(1);
    }
    pair::<i32, i32>::from_pair_usize(make_pair::<Ptr<usize>, Ptr<usize>, _, _, _, _>(leading_end, trailing_start))
}

pub unsafe fn trim_white_space_or_line_terminator(
    isolate: Ptr<Isolate>,
    mut string: Handle_2<String>,
) -> Handle_2<String> {
    string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
    let whitespace_offsets = pair::<i32, u32>::new_i32();
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
        if flat.is_one_byte() {
            whitespace_offsets.assign_move_(Ptr::to(&mut find_leading_and_trailing_white_space_or_line_terminator_u8(
                flat.to_one_byte_vector(),
            )));
        } else {
            whitespace_offsets.assign_move_(Ptr::to(
                &mut find_leading_and_trailing_white_space_or_line_terminator_u16(flat.to_uc16_vector()),
            ));
        }
    }
    if whitespace_offsets.first == 0 && string.length() == whitespace_offsets.second {
        return string;
    }
    isolate.factory().new_sub_string_handle(string, whitespace_offsets.first as u32, whitespace_offsets.second)
}

impl IntlMathematicalValue {
    /// https://tc39.es/ecma262/#sec-tointlmathematicalvalue
    pub unsafe fn from(isolate: Ptr<Isolate>, value: Handle<Object>) -> Maybe<Self> {
        let factory = isolate.factory();
        // 1. Let primValue be ? ToPrimitive(value, number).
        let mut prim_value = Handle::<Object>::new();
        if is_js_receiver(value.deref_object()) {
            if !JSReceiver::to_primitive_handle(
                isolate,
                cast::<JSReceiver, Object, _, _>(value),
                ToPrimitiveHint::Number,
            )
            .to_2(prim_value.p())
            {
                rt::dcheck!(isolate.has_exception());
                return Maybe::from_null_maybe_type(NULL_MAYBE);
            }
        } else {
            prim_value = value;
        }
        let mut result = Self::new();
        // 2. If Type(primValue) is BigInt, return the mathematical value of
        // primValue.
        if is_bigint(prim_value.deref_object()) {
            result.value = prim_value;
            result.approx = cast::<BigInt, Object, _, Handle_2<BigInt>>(prim_value).as_int64(Ptr::null()) as f64;
            return just_copy(result);
        }
        if is_oddball(prim_value.deref_object()) {
            prim_value = Handle::<Object>::from_handle_number(Oddball::to_number_with_isolate(
                isolate,
                DirectHandle::from_handle(cast::<Oddball, Object, _, Handle_2<Oddball>>(prim_value)),
            ));
        }
        if is_number(prim_value.deref_object()) {
            result.value = prim_value;
            result.approx = Object::number_value_object(prim_value.deref_object());
            return just_copy(result);
        }
        if !is_string(prim_value.deref_object()) {
            // No need to convert from Number to String, just call ToNumber.
            if !Object::to_number_object_handle(isolate, prim_value).to_3::<_, Handle<Number>>(result.value.p()) {
                rt::dcheck!(isolate.has_exception());
                return Maybe::from_null_maybe_type(NULL_MAYBE);
            }
            result.approx = Object::number_value_object(result.value.deref_object());
            return just_copy(result);
        }
        let mut string = cast::<String, Object, _, Handle_2<String>>(prim_value);
        string = trim_white_space_or_line_terminator(isolate, string);
        if string.length() == 0 {
            result.value = Handle::<Object>::from_handle_smi(handle(Smi::zero(), isolate));
            result.approx = 0.0;
            return just_copy(result);
        }
        // We may have a NonDecimalIntegerLiteral:
        if 2 < string.length() && string.get(0) == b'0' as u16 {
            let ch = string.get(1);
            if ch == b'b' as u16
                || ch == b'B' as u16
                || ch == b'o' as u16
                || ch == b'O' as u16
                || ch == b'x' as u16
                || ch == b'X' as u16
            {
                result.approx = string_to_double_isolate(
                    isolate,
                    DirectHandle::from_handle(string),
                    ConversionFlag::ALLOW_NON_DECIMAL_PREFIX,
                    0.0,
                );
                // If approx is within the precision, just return as Number.
                if result.approx < MAX_SAFE_INTEGER {
                    result.value =
                        Handle::<Object>::from_handle_number(isolate.factory().new_number_young(result.approx));
                    return just_copy(result);
                }
                // Otherwise return the BigInt
                let maybe_bigint = string_to_bigint(isolate, DirectHandle::from_handle(string));
                // If the parsing of BigInt fail, return nan
                if !maybe_bigint.to_handle_3::<_, Handle_2<BigInt>>(result.value.p()) {
                    if isolate.has_exception() {
                        return nothing::<Self>();
                    }
                    result.value = Handle::<Object>::from_handle(factory.nan_value());
                }
                return just_copy(result);
            }
        }
        // If it does not fit StrDecimalLiteral StrWhiteSpace_opt, string_to_double will
        // parse it as NaN, in that case, return NaN.
        result.approx = string_to_double_isolate(
            isolate,
            DirectHandle::from_handle(string),
            ConversionFlag::NO_CONVERSION_FLAG,
            0.0,
        );
        if isnan_f64(result.approx) {
            result.value = Handle::<Object>::from_handle(factory.nan_value());
            return just_copy(result);
        }
        // Handle Infinity / +Infinity / -Infinity
        if !isfinite_f64(result.approx) {
            if result.approx < 0.0 {
                result.value = Handle::<Object>::from_handle(factory.minus_infinity_value());
            } else {
                result.value = Handle::<Object>::from_handle(factory.infinity_value());
            }
            return just_copy(result);
        }
        // At this point, str is for sure fit
        // "StrNumericLiteral StrWhiteSpace_opt" excluding "(+|-)?Infinity"
        result.value = Handle::<Object>::from_handle(string);
        just_copy(result)
    }

    pub unsafe fn to_formattable(&self, ret: Ptr<Maybe<Formattable>>, isolate: Ptr<Isolate>) {
        if is_number(self.value.deref_object()) {
            {
                rt::temp!(t, Formattable);
                construct_from_f64(t.p().raw(), self.approx);
                just_3(ret, t.live());
            }
            return;
        }
        let mut string = <DirectHandle<String>>::new();
        if !self.to_string(isolate).to_direct_handle_direct_handle_ptr(string.p()) {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if exceeds_max_icu_formatted_digits(string) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_type_error(MessageTemplate::IcuError).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        let mut status = U_ZERO_ERROR;
        {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
            let length = signed_string_length_direct_handle(string);
            if flat.is_one_byte() {
                rt::local!(result, Formattable);
                construct_with_number(
                    result.raw(),
                    rt::same_bytes(StringPiece::with_offset(flat.to_one_byte_vector().begin().cast(), length)),
                    status.p().raw(),
                );
                let _result = rt::guard(result);
                if u_success(status) != 0 {
                    just_copy_2(ret, result);
                    return;
                }
            } else {
                rt::object!(string, converted = string.to_std_string());
                rt::local!(result, Formattable);
                construct_with_number(
                    result.raw(),
                    rt::same_bytes(StringPiece::from_string(converted)),
                    status.p().raw(),
                );
                let _result = rt::guard(result);
                if u_success(status) != 0 {
                    just_copy_2(ret, result);
                    return;
                }
            }
        }
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_type_error(MessageTemplate::IcuError).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        ret.construct_from_null_maybe_type(NULL_MAYBE);
        return;
    }
}

pub unsafe fn cmp_number_format_span(a: NumberFormatSpan, b: NumberFormatSpan) -> bool {
    // Regions that start earlier should be encountered earlier.
    if a.begin_pos < b.begin_pos {
        return true;
    }
    if a.begin_pos > b.begin_pos {
        return false;
    }
    // For regions that start in the same place, regions that last longer should
    // be encountered earlier.
    if a.end_pos < b.end_pos {
        return false;
    }
    if a.end_pos > b.end_pos {
        return true;
    }
    // For regions that are exactly the same, one of them must be the "literal"
    // backdrop we added, which has a field_id of -1, so consider higher field_ids
    // to be later.
    a.field_id < b.field_id
}

pub unsafe fn cmp_number_format_span_plain(p0: *const NumberFormatSpan, p1: *const NumberFormatSpan) -> bool {
    cmp_number_format_span(*p0, *p1)
}

/// Flattens a list of possibly-overlapping "regions" to a list of
/// non-overlapping "parts". At least one of the input regions must span the
/// entire space of possible indexes. The regions parameter will sorted in-place
/// according to some criteria; this is done for performance to avoid copying the
/// input.
pub unsafe fn flatten_regions_to_parts(
    ret: Ptr<vector<NumberFormatSpan, allocator<NumberFormatSpan>>>,
    regions: Ptr<vector<NumberFormatSpan, allocator<NumberFormatSpan>>>,
) {
    // The intention of this algorithm is that it's used to translate ICU "fields"
    // to JavaScript "parts" of a formatted string. Each ICU field and JavaScript
    // part has an integer field_id, which corresponds to something like "grouping
    // separator", "fraction", or "percent sign", and has a begin and end
    // position. Here's a diagram of:

    // var nf = new Intl.NumberFormat(['de'], {style:'currency',currency:'EUR'});
    // nf.formatToParts(123456.78);

    //               :       6
    //  input regions:    0000000211 7
    // ('-' means -1):    ------------
    // formatted string: "123.456,78 €"
    // output parts:      0006000211-7

    // To illustrate the requirements of this algorithm, here's a contrived and
    // convoluted example of inputs and expected outputs:

    //              :          4
    //              :      22 33    3
    //              :      11111   22
    // input regions:     0000000  111
    //              :     ------------
    // formatted string: "abcdefghijkl"
    // output parts:      0221340--231
    // (The characters in the formatted string are irrelevant to this function.)

    // We arrange the overlapping input regions like a mountain range where
    // smaller regions are "on top" of larger regions, and we output a birds-eye
    // view of the mountains, so that smaller regions take priority over larger
    // regions.
    sort_with_comp::<
        _,
        Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
        Ptr<NumberFormatSpan>,
        _,
        _,
        __unwrap_iter_impl<__wrap_iter<Ptr<NumberFormatSpan>>>,
    >(regions.begin_mut(), regions.end_mut(), Some(cmp_number_format_span_plain));
    rt::scoped!(vector<usize, allocator<usize>>, overlapping_region_index_stack = vector::<usize, allocator<usize>>::new());
    // At least one item in regions must be a region spanning the entire string.
    // Due to the sorting above, the first item in the vector will be one of them.
    overlapping_region_index_stack.push_back_usize(0);
    let mut top_region = *regions.at_mut(0);
    let mut region_iterator: usize = 1;
    let entire_size = top_region.end_pos;
    *ret.m() = vector::new();
    let _out_parts = rt::guard(ret);
    // The "climber" is a cursor that advances from left to right climbing "up"
    // and "down" the mountains. Whenever the climber moves to the right, that
    // represents an item of output.
    let mut climber: i32 = 0;
    while climber < entire_size {
        let next_region_begin_pos: i32 = if region_iterator < regions.size() {
            regions.at_mut(region_iterator).begin_pos
        } else {
            // finish off the rest of the input by proceeding to the end.
            entire_size
        };
        if climber < next_region_begin_pos {
            while top_region.end_pos < next_region_begin_pos {
                if climber < top_region.end_pos {
                    // step down
                    ret.push_back_move(NumberFormatSpan::new(top_region.field_id, climber, top_region.end_pos));
                    climber = top_region.end_pos;
                } else {
                    // drop down
                }
                overlapping_region_index_stack.pop_back();
                top_region = *regions.at_mut(*overlapping_region_index_stack.back_mut());
            }
            if climber < next_region_begin_pos {
                // cross a plateau/mesa/valley
                ret.push_back_move(NumberFormatSpan::new(top_region.field_id, climber, next_region_begin_pos));
                climber = next_region_begin_pos;
            }
        }
        if region_iterator < regions.size() {
            overlapping_region_index_stack.push_back_usize(region_iterator);
            region_iterator += 1;
            top_region = *regions.at_mut(*overlapping_region_index_stack.back_mut());
        }
    }
    core::mem::forget(_out_parts);
}

pub unsafe fn construct_parts(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
    result: DirectHandle<JSArray>,
    start_index: i32,
    style_is_unit: bool,
    is_nan: bool,
    output_source: bool,
    output_unit: bool,
    unit: DirectHandle<String>,
) -> Maybe<i32> {
    let mut status = U_ZERO_ERROR;
    rt::local!(formatted_text, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedValueVtable>>()).to_string)(
        formatted_text.raw(),
        formatted.raw(),
        status.p().raw(),
    );
    let _formatted_text = rt::guard(formatted_text);
    if u_failure(status) != 0 {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_type_error(MessageTemplate::IcuError).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    let length = formatted_text.length();
    let mut index = start_index;
    if length == 0 {
        return just_copy(index);
    }
    rt::scoped!(vector<NumberFormatSpan, allocator<NumberFormatSpan>>, regions = vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::new());
    // Add a "literal" backdrop for the entire string. This will be used if no
    // other region covers some part of the formatted string. It's possible
    // there's another field with exactly the same begin and end as this backdrop,
    // in which case the backdrop's field_id of -1 will give it lower priority.
    regions.push_back_move(NumberFormatSpan::new(-1, 0, formatted_text.length()));
    rt::local!(tracker = FormatRangeSourceTracker::construct());
    {
        rt::local!(cfpos, ConstrainedFieldPosition);
        construct_6(cfpos.raw());
        let _cfpos = rt::guard(cfpos);
        while ((*formatted.cast::<Ptr<FormattedValueVtable>>()).next_position)(
            formatted.raw(),
            cfpos.raw(),
            status.p().raw(),
        ) != 0
        {
            let category = cfpos.get_category();
            let field = cfpos.get_field();
            let start = cfpos.get_start();
            let limit = cfpos.get_limit();
            if category == UFIELD_CATEGORY_NUMBER_RANGE_SPAN as i32 {
                rt::dcheck!(field <= 2);
                (*tracker).add(field, start, limit);
            } else {
                regions.push_back_move(NumberFormatSpan::new(field, start, limit));
            }
        }
    }
    rt::object!(vector<NumberFormatSpan, allocator<NumberFormatSpan>>, parts = flatten_regions_to_parts(regions.p()));
    let it = parts.begin_mut();
    while lt_strong_ordering_2(cmp(it, parts.end_mut()), CmpUnspecifiedParam { _empty: 0 }) {
        let part = *it.deref();
        let mut field_type_string =
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().literal_string());
        if part.field_id != -1 {
            if style_is_unit && part.field_id == UNUM_PERCENT_FIELD as i32 {
                // Special case when style is unit.
                field_type_string =
                    <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().unit_string());
            } else {
                field_type_string = Intl::number_field_to_type(isolate, part.p(), formatted_text, is_nan);
            }
        }
        let mut substring = <DirectHandle<String>>::new();
        if !Intl::to_string_with_begin(isolate, formatted_text, part.begin_pos, part.end_pos).to(substring.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
        }
        if output_source {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                field_type_string,
                substring,
                DirectHandle::from_handle_internalized_string(isolate.factory().source_string()),
                Intl::source_string(isolate, tracker.get_source(part.begin_pos, part.end_pos)),
            );
        } else if output_unit {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                field_type_string,
                substring,
                DirectHandle::from_handle_internalized_string(isolate.factory().unit_string()),
                unit,
            );
        } else {
            Intl::add_element(isolate, result, index as u32, field_type_string, substring);
        }
        index = index.wrapping_add(1);
        it.post_inc(0);
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(result.deref()));
    just_copy(index)
}

impl Intl {
    /// A helper function to implement formatToParts which add element to array
    pub unsafe fn add_number_elements(
        isolate: Ptr<Isolate>,
        formatted: Ptr<FormattedValue>,
        result: DirectHandle<JSArray>,
        start_index: i32,
        unit: DirectHandle<String>,
    ) -> Maybe<i32> {
        construct_parts(isolate, formatted, result, start_index, true, false, false, true, unit)
    }
}

/// https://tc39.es/ecma262/#sec-partitionnumberrangepattern
pub unsafe fn partition_number_range_pattern_js_array(
    isolate: Ptr<Isolate>,
    number_format: DirectHandle<JSNumberFormat>,
    start: Handle<Object>,
    end: Handle<Object>,
    func_name: Ptr<i8>,
) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    // 4. Let x be ? ToIntlMathematicalValue(start).
    let mut x = IntlMathematicalValue::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(x.p(), IntlMathematicalValue::from(isolate, start));
    // 5. Let y be ? ToIntlMathematicalValue(end).
    let mut y = IntlMathematicalValue::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(y.p(), IntlMathematicalValue::from(isolate, end));
    // 1. If x is not-a-number or y is not-a-number, throw a RangeError exception.
    if x.is_nan() {
        throw_new_error!(
            isolate,
            new_range_error_with_2_args_object_handle(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"start\0")), AllocationType::Young),
                start
            )
        );
    }
    if y.is_nan() {
        throw_new_error!(
            isolate,
            new_range_error_with_2_args_object_handle(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"end\0")), AllocationType::Young),
                end
            )
        );
    }
    rt::scoped!(
        ManagedPtr<LocalizedNumberFormatter>,
        icu_number_formatter = number_format.icu_number_formatter().ptr_localized_number_formatter()
    );
    rt::object!(
        Maybe<LocalizedNumberRangeFormatter>,
        maybe_range_formatter =
            JSNumberFormat::get_range_formatter(isolate, number_format.locale(), icu_number_formatter.deref())
    );
    if maybe_range_formatter.is_empty_2() {
        return MaybeDirectHandle::<JSArray>::new();
    }
    rt::object!(
        LocalizedNumberRangeFormatter,
        nrfmt = maybe_range_formatter.from_just_localized_number_range_formatter()
    );
    rt::object!(
        Maybe<FormattedNumberRange>,
        maybe_formatted = IntlMathematicalValue::format_range(isolate, nrfmt, x.p(), y.p())
    );
    if maybe_formatted.is_empty_2() {
        return MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new());
    }
    rt::object!(FormattedNumberRange, mut formatted = maybe_formatted.from_just_move_formatted_number_range());
    // is_nan
    format_range_to_js_array(isolate, formatted.base.p(), icu_number_formatter.raw(), false)
}

pub unsafe fn partition_number_range_pattern_string(
    isolate: Ptr<Isolate>,
    number_format: DirectHandle<JSNumberFormat>,
    start: Handle<Object>,
    end: Handle<Object>,
    func_name: Ptr<i8>,
) -> MaybeDirectHandle<String> {
    let factory = isolate.factory();
    // 4. Let x be ? ToIntlMathematicalValue(start).
    let mut x = IntlMathematicalValue::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(x.p(), IntlMathematicalValue::from(isolate, start));
    // 5. Let y be ? ToIntlMathematicalValue(end).
    let mut y = IntlMathematicalValue::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(y.p(), IntlMathematicalValue::from(isolate, end));
    // 1. If x is not-a-number or y is not-a-number, throw a RangeError exception.
    if x.is_nan() {
        throw_new_error!(
            isolate,
            new_range_error_with_2_args_object_handle(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<6>(Ptr::new(rt::literal(b"start\0")), AllocationType::Young),
                start
            )
        );
    }
    if y.is_nan() {
        throw_new_error!(
            isolate,
            new_range_error_with_2_args_object_handle(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"end\0")), AllocationType::Young),
                end
            )
        );
    }
    rt::scoped!(
        ManagedPtr<LocalizedNumberFormatter>,
        icu_number_formatter = number_format.icu_number_formatter().ptr_localized_number_formatter()
    );
    rt::object!(
        Maybe<LocalizedNumberRangeFormatter>,
        maybe_range_formatter =
            JSNumberFormat::get_range_formatter(isolate, number_format.locale(), icu_number_formatter.deref())
    );
    if maybe_range_formatter.is_empty_2() {
        return MaybeDirectHandle::<String>::new();
    }
    rt::object!(
        LocalizedNumberRangeFormatter,
        nrfmt = maybe_range_formatter.from_just_localized_number_range_formatter()
    );
    rt::object!(
        Maybe<FormattedNumberRange>,
        maybe_formatted = IntlMathematicalValue::format_range(isolate, nrfmt, x.p(), y.p())
    );
    if maybe_formatted.is_empty_2() {
        return MaybeDirectHandle::from_direct_handle(<DirectHandle<String>>::new());
    }
    rt::object!(FormattedNumberRange, mut formatted = maybe_formatted.from_just_move_formatted_number_range());
    // is_nan
    format_to_string_with_localized_number_formatter(isolate, formatted.base.p(), icu_number_formatter.raw(), false)
}

pub unsafe fn format_to_string(isolate: Ptr<Isolate>, formatted: Ptr<FormattedValue>) -> MaybeDirectHandle<String> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedValueVtable>>()).to_string)(result.raw(), formatted.raw(), status.p().raw());
    let _result = rt::guard(result);
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
}

pub unsafe fn format_to_string_with_localized_number_formatter(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
    p3: Ptr<LocalizedNumberFormatter>,
    p4: bool,
) -> MaybeDirectHandle<String> {
    format_to_string(isolate, formatted)
}

pub unsafe fn format_to_js_array(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
    lfmt: Ptr<LocalizedNumberFormatter>,
    is_nan: bool,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    let is_unit: bool = {
        rt::temp!(t, UnicodeString);
        to_skeleton(
            t.p().raw(),
            lfmt.raw() as *const NumberFormatterSettings<LocalizedNumberFormatter>,
            status.p().raw(),
        );
        matches!(style_from_skeleton(t.live()), Style::UNIT)
    };
    check_4!(u_success(status), c"U_SUCCESS(status)");
    let factory = isolate.factory();
    let result = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let mut format_to_parts: i32 = 0;
    assign_return_on_exception!(
        format_to_parts.p(),
        construct_parts(isolate, formatted, result, 0, is_unit, is_nan, output_source, false, DirectHandle::new())
    );
    MaybeDirectHandle::from_direct_handle(result)
}

pub unsafe fn format_range_to_js_array(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
    lfmt: Ptr<LocalizedNumberFormatter>,
    is_nan: bool,
) -> MaybeDirectHandle<JSArray> {
    format_to_js_array(isolate, formatted, lfmt, is_nan, true)
}

impl JSNumberFormat {
    pub unsafe fn get_range_formatter(
        ret: Ptr<Maybe<LocalizedNumberRangeFormatter>>,
        isolate: Ptr<Isolate>,
        locale: Tagged<String>,
        number_formatter: Ptr<LocalizedNumberFormatter>,
    ) {
        let mut status = U_ZERO_ERROR;
        rt::local!(perror, UParseError);
        rt::object!(string, locale_str = locale.to_std_string());
        rt::local!(range_formatter, LocalizedNumberRangeFormatter);
        {
            rt::temp!(t, UnlocalizedNumberRangeFormatter);
            *t.p().m() = rt::zeroed!(UnlocalizedNumberRangeFormatter);
            t.p().construct();
            rt::temp!(t_2, UnicodeString);
            rt::temp!(t_3, UnlocalizedNumberFormatter);
            rt::temp!(t_4, UnlocalizedNumberRangeFormatter);
            number_formatter_both(
                t_4.p().raw(),
                t.live().raw() as *mut NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>,
                ({
                    to_skeleton(
                        t_2.p().raw(),
                        number_formatter.raw() as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                        status.p().raw(),
                    );
                    for_skeleton(t_3.p().raw(), t_2.live().raw(), perror.raw(), status.p().raw());
                    t_3.live()
                })
                .raw(),
            );
            rt::temp!(t_5, Locale);
            locale_move_2(
                range_formatter.raw(),
                t_4.live().raw(),
                ({
                    for_language_tag(
                        t_5.p().raw(),
                        rt::same_bytes(StringPiece::from_string(locale_str)),
                        status.p().raw(),
                    );
                    t_5.live()
                })
                .raw(),
            );
        }
        let _range_formatter = rt::guard(range_formatter);
        if u_failure(status) != 0 {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_type_error(MessageTemplate::IcuError).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        just_copy_2(ret, range_formatter);
    }

    pub unsafe fn format_numeric(
        isolate: Ptr<Isolate>,
        lfmt: Ptr<LocalizedNumberFormatter>,
        numeric_obj: Handle<Object>,
    ) -> MaybeDirectHandle<String> {
        rt::object!(Maybe<FormattedNumber>, maybe_format = icu_format_number(isolate, lfmt, numeric_obj));
        if maybe_format.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<String>>::new());
        }
        rt::object!(FormattedNumber, mut formatted = maybe_format.from_just_move_formatted_number());
        format_to_string(isolate, formatted.base.p())
    }

    /// https://tc39.es/ecma262/#sec-number-format-functions
    pub unsafe fn number_format_function(
        isolate: Ptr<Isolate>,
        number_format: DirectHandle<Self>,
        value: Handle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 4. Let x be ? ToIntlMathematicalValue(value).
        let mut x = IntlMathematicalValue::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(x.p(), IntlMathematicalValue::from(isolate, value));
        // 5. Return FormatNumeric(nf, x).
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            lfmt = number_format.icu_number_formatter().ptr_localized_number_formatter()
        );
        rt::object!(
            Maybe<FormattedNumber>,
            maybe_formatted = IntlMathematicalValue::format_numeric(isolate, lfmt.raw(), x.p())
        );
        if maybe_formatted.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<String>>::new());
        }
        rt::object!(FormattedNumber, mut formatted = maybe_formatted.from_just_move_formatted_number());
        format_to_string(isolate, formatted.base.p())
    }

    pub unsafe fn format_to_parts(
        isolate: Ptr<Isolate>,
        number_format: DirectHandle<Self>,
        numeric_obj: Handle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let mut value = IntlMathematicalValue::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(value.p(), IntlMathematicalValue::from(isolate, numeric_obj));
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            lfmt = number_format.icu_number_formatter().ptr_localized_number_formatter()
        );
        rt::object!(
            Maybe<FormattedNumber>,
            maybe_formatted = IntlMathematicalValue::format_numeric(isolate, lfmt.raw(), value.p())
        );
        if maybe_formatted.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<JSArray>>::new());
        }
        rt::object!(FormattedNumber, mut formatted = maybe_formatted.from_just_move_formatted_number());
        format_to_js_array(isolate, formatted.base.p(), lfmt.raw(), value.is_nan(), false)
    }

    // https://tc39.es/ecma262/#sec-number-format-functions

    /// https://tc39.es/ecma402/#sec-formatnumericrange
    pub unsafe fn format_numeric_range(
        isolate: Ptr<Isolate>,
        number_format: DirectHandle<Self>,
        x_obj: Handle<Object>,
        y_obj: Handle<Object>,
    ) -> MaybeDirectHandle<String> {
        partition_number_range_pattern_string(
            isolate,
            number_format,
            x_obj,
            y_obj,
            c"Intl.NumberFormat.prototype.formatRange".p(),
        )
    }

    /// https://tc39.es/ecma402/#sec-formatnumericrangetoparts
    pub unsafe fn format_numeric_range_to_parts(
        isolate: Ptr<Isolate>,
        number_format: DirectHandle<Self>,
        x_obj: Handle<Object>,
        y_obj: Handle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        partition_number_range_pattern_js_array(
            isolate,
            number_format,
            x_obj,
            y_obj,
            c"Intl.NumberFormat.prototype.formatRangeToParts".p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckNumberElements {
    pub _empty: u8,
}

impl CheckNumberElements {
    #[inline]
    pub unsafe fn key() -> Ptr<i8> { c"NumberElements".p() }

    #[inline]
    pub unsafe fn path() -> Ptr<i8> { Ptr::null() }
}

rt::forward!(CheckNumberElements as Key: key() -> Ptr<i8> = Self::key);
rt::forward!(CheckNumberElements as Path: path() -> Ptr<i8> = Self::path);

impl JSNumberFormat {
    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { AVAILABLE_LOCALES.p().pointer::<24>().get() }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckNumberElements> = rt::Global::zeroed();
