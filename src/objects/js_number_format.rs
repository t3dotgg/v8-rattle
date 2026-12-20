// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-number-format-inl.h, src/objects/js-number-format.cc, src/objects/js-number-format.h

use crate::imports;
use crate::experimental::redline::base::json_parser::Construct;
use crate::experimental::redline::fast::scope::New;
use crate::imports::{
    adopt_symbols_2, assign_measure_unit, assign_move_formatted_number, assign_move_measure_unit,
    assign_move_unicode_string, assign_move_unlocalized_number_formatter, compact_long, compact_short, construct_5,
    construct_6, construct_8, construct_copy, construct_copy_measure_unit, construct_from_f64, construct_from_str,
    construct_from_str_2, construct_with_iso_code, construct_with_number, create_instance_by_name, engineering,
    eq_u_object, for_language_tag, for_skeleton, format_decimal, format_double, format_formattable_range,
    get_available, get_percent, get_subtype, get_type, grouping_2, increment_exact, integer_width_2, locale,
    locale_mut_2, min_max_fraction, min_max_significant_digits, number_formatter_both, per_unit, power_of_ten,
    precision_2, rounding_mode, rounding_mode_mut_2, scale_mut, scientific, set_unicode_keyword_value, sign_2, simple,
    strcmp, temp_sub_string, to_skeleton, trailing_zero_display, ucurr_get_default_fraction_digits_78, unit_2,
    unit_width, unlimited, with_min_fraction, with_significant_digits, zero_fill_to,
};
use crate::include::v8_internal::ICU_LOCALIZED_NUMBER_FORMATTER_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{
    Maybe, MaybeMeasureUnit, NULL_MAYBE, just, just_2, just_formattable, just_localized_number_range_formatter,
    just_move, just_move_formattable, just_move_formatted_number, just_move_formatted_number_range, nothing, nothing_4,
};
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp, transform_i8_fn};
use crate::lib::array::{array, to_array_2, to_array_3, to_array_4, to_array_5};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::ctype::toupper;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, cmp_ptr, eq_wrap_iter};
use crate::lib::map::{MapMeasureUnit, MapStringBasicStringString, __map_iterator, ne};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::{allocator, make_shared};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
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
use crate::lib::tree::{TreeIteratorMeasureUnit, TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::{
    PairStringBasicStringConstMeasureUnit, PairStringBasicStringConstStringBasicStringConst, make_pair, pair,
};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorMeasureUnit, VectorNumberFormatSpan, VectorStringAllocator,
};
use crate::opaque::{ValueTypeMeasureUnit, ValueTypeStringBasicStringConst};
use crate::src::base::bounds::is_in_range_i32_i8;
use crate::src::base::lazy_instance::{LazyInstanceImplCheckNumberElements, LazyInstanceImplUnitFactory};
use crate::src::base::logging::{check, check_4};
use crate::src::base::vector::ConstVector;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationType, MAX_SAFE_INTEGER, NewJSObjectType, ShouldThrow, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return, throw_new_error_4};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::numbers::conversions::{ConversionFlag, string_to_bigint, string_to_double_isolate};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    is_bigint, is_js_number_format, is_js_number_format_heap_object, is_js_receiver, is_oddball, is_string,
};
use crate::src::objects::intl_objects::{
    AvailableLocales, CompactDisplay, FormatRangeSourceTracker, Intl, IntlNotation, IntlRoundingMode, Key,
    MatcherOption, NumberFormatDigitOptions, NumberFormatSpan, Path, ResolvedLocale, RoundingType, TrailingZeroDisplay,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_date_time_format::Make;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_string_option, get_string_option_string_view_compact_display,
    get_string_option_string_view_currency_display, get_string_option_string_view_currency_sign,
    get_string_option_string_view_intl_notation, get_string_option_string_view_sign_display,
    get_string_option_string_view_style, get_string_option_string_view_unit_display, get_string_or_boolean_option,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedJSFunctionUndefined, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberJSFunctionUndefined};
use crate::src::objects::union::Union;
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::strings::char_predicates::{ascii_alpha_to_lower, is_decimal_digit, is_white_space_or_line_terminator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNumberFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_number_formatter: TaggedMember<Foreign>,
    pub bound_format: TaggedMemberJSFunctionUndefined,
}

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
    pub unsafe fn new() -> Self { Self { approx: 0.0, value: Handle::<Object>::new() } }
}

impl New for IntlMathematicalValue {
    #[inline(always)]
    unsafe fn new() -> Self { IntlMathematicalValue::new() }
}

impl JSNumberFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_number_formatter(this: *const Self) -> Tagged<Managed<LocalizedNumberFormatter>> {
        cast::<Tagged<Foreign>, Tagged<Managed<LocalizedNumberFormatter>>, Managed<LocalizedNumberFormatter>, Foreign>(
            (*this).icu_number_formatter.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_number_formatter(
        this: *mut Self,
        value: Tagged<Managed<LocalizedNumberFormatter>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_number_formatter,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<LocalizedNumberFormatter>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_format(this: *const Self) -> TaggedJSFunctionUndefined { (*this).bound_format.load_2() }

    #[inline]
    pub unsafe fn set_bound_format(this: *mut Self, value: TaggedJSFunctionUndefined, mode: WriteBarrierMode) {
        TaggedMemberJSFunctionUndefined::store_heap_object_ptr(
            &raw mut (*this).bound_format,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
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
            UNUM_SIGN_AUTO
        }
        SignDisplay::NEVER => UNUM_SIGN_NEVER,
        SignDisplay::ALWAYS => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING_ALWAYS;
            }
            UNUM_SIGN_ALWAYS
        }
        SignDisplay::EXCEPT_ZERO => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO;
            }
            UNUM_SIGN_EXCEPT_ZERO
        }
        SignDisplay::NEGATIVE => {
            if matches!(currency_sign, CurrencySign::ACCOUNTING) {
                return UNUM_SIGN_ACCOUNTING_NEGATIVE;
            }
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

pub unsafe fn create_unit_map(ret: *mut MapMeasureUnit) {
    let mut status = U_ZERO_ERROR;
    let mut total = get_available(std::ptr::null_mut::<MeasureUnit>(), 0, &raw mut status);
    status = U_ZERO_ERROR;
    rt::object!(units = VectorMeasureUnit::construct(total as usize));
    total = get_available(VectorMeasureUnit::data(units), total, &raw mut status);
    MapMeasureUnit::construct(ret);
    let _map = rt::guard(ret);
    rt::object!(SetStringString, sanctioned = Intl::sanctioned_simple_units());
    let mut it = VectorMeasureUnit::begin(units);
    while !eq_wrap_iter::<MeasureUnit>(it, VectorMeasureUnit::end(units)) {
        // Need to skip none/percent
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), get_subtype(it.arrow()), rt::zeroed!(allocator<i8>));
            SetStringString::count_string(sanctioned, t.live()) > 0
                && strcmp(c"none".as_ptr(), get_type(it.arrow())) != 0
        } {
            {
                rt::temp!(t, basic_string<i8>);
                let a = it.deref() as *const MeasureUnit;
                <basic_string<i8>>::construct_with_s(t.p(), get_subtype(it.arrow()), rt::zeroed!(allocator<i8>));
                assign_measure_unit(MapMeasureUnit::index_move_measure_unit(ret, t.live()), a);
            }
        }
        __wrap_iter::<*mut MeasureUnit>::inc_2(&raw mut it);
    }
    core::mem::forget(_map);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitFactory {
    pub vptr: *const rt::Table,
    /// std::less<> is a transparent comparator and allows for
    /// comparing against std::string_views
    pub map: MapMeasureUnit,
}

impl UnitFactory {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const UNIT_FACTORY_VTABLE.0.0.slots as *const rt::Table;
        create_unit_map(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const UNIT_FACTORY_VTABLE.0.0.slots as *const rt::Table;
        MapMeasureUnit::destroy_measure_unit(&raw mut (*this).map);
    }

    /// https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    #[inline]
    pub unsafe fn create(ret: *mut MeasureUnit, this: *mut Self, unit_identifier: basic_string_view<i8, CharTraitsI8>) {
        // 1. If unitIdentifier is in the following list, return true.
        let found = MapMeasureUnit::find_less::<basic_string_view<i8, CharTraitsI8>>(
            &raw mut (*this).map,
            &raw const unit_identifier,
        );
        if ne::<basic_string<i8>, MeasureUnit, __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>>(
            found,
            MapMeasureUnit::end(&raw mut (*this).map),
        ) {
            construct_copy_measure_unit(
                ret,
                &raw const (*__map_iterator::<TreeIteratorMeasureUnit>::arrow(&raw const found)).second,
            );
            return;
        }
        // 2. Return false.
        construct_8(ret);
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
    type_info: std::ptr::null(),
    slots: UnitFactoryVtable {
        destroy: UnitFactory::destroy,
        delete: |p0| unsafe {
            UnitFactory::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Construct for UnitFactory {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { UnitFactory::construct(this) }
}

/// https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
pub unsafe fn is_sanctioned_unit_identifier(ret: *mut MeasureUnit, unit: basic_string_view<i8, CharTraitsI8>) {
    UnitFactory::create(
        ret,
        LazyInstanceImplUnitFactory::pointer::<32>(IS_SANCTIONED_UNIT_IDENTIFIER_FACTORY.p()),
        unit,
    );
}

pub static IS_SANCTIONED_UNIT_IDENTIFIER_FACTORY: rt::Global<LazyInstanceImplUnitFactory> = rt::Global::zeroed();

/// https://tc39.es/ecma402/#sec-iswellformedunitidentifier
pub unsafe fn is_well_formed_unit_identifier(
    ret: *mut MaybeMeasureUnit,
    isolate: *mut Isolate,
    unit: basic_string_view<i8, CharTraitsI8>,
) {
    rt::object!(MeasureUnit, result = is_sanctioned_unit_identifier(unit));
    rt::object!(MeasureUnit, none = construct_8());
    // 1. If the result of IsSanctionedUnitIdentifier(unitIdentifier) is true,
    // then
    if MeasureUnit::ne(result, none as *const UObject) {
        // a. Return true.
        rt::object!(pair = pair::<MeasureUnit, MeasureUnit>::construct_with_u1_measure_unit(result, none));
        just_2::<pair<MeasureUnit, MeasureUnit>>(ret, pair);
        return;
    }
    // 2. If the substring "-per-" does not occur exactly once in unitIdentifier,
    // then
    let first_per = unit.find_str_2(c"-per-".as_ptr(), 0);
    if first_per == usize::MAX || unit.find_str_2(c"-per-".as_ptr(), first_per.wrapping_add(5)) != usize::MAX {
        // a. Return false.
        nothing_4::<pair<MeasureUnit, MeasureUnit>>(ret);
        return;
    }
    // 3. Let numerator be the substring of unitIdentifier from the beginning to
    // just before "-per-".
    let numerator = unit.substr_i8(0, first_per);
    // 4. If the result of IsSanctionedUnitIdentifier(numerator) is false, then
    {
        rt::temp!(t, MeasureUnit);
        is_sanctioned_unit_identifier(t.p(), numerator);
        assign_move_measure_unit(result, t.live());
    }
    if eq_u_object(result, none as *const UObject) {
        // a. Return false.
        nothing_4::<pair<MeasureUnit, MeasureUnit>>(ret);
        return;
    }
    // 5. Let denominator be the substring of unitIdentifier from just after
    // "-per-" to the end.
    let denominator = unit.substr_i8(first_per.wrapping_add(5), usize::MAX);
    // 6. If the result of IsSanctionedUnitIdentifier(denominator) is false, then
    rt::object!(MeasureUnit, den_result = is_sanctioned_unit_identifier(denominator));
    if eq_u_object(den_result, none as *const UObject) {
        // a. Return false.
        nothing_4::<pair<MeasureUnit, MeasureUnit>>(ret);
        return;
    }
    // 7. Return true.
    rt::object!(pair = pair::<MeasureUnit, MeasureUnit>::construct_with_u1_measure_unit(result, den_result));
    just_2::<pair<MeasureUnit, MeasureUnit>>(ret, pair);
}

/// ecma-402/#sec-currencydigits
/// The currency is expected to an all upper case string value.
pub unsafe fn currency_digits(currency: *const UnicodeString) -> i32 {
    let mut status = U_ZERO_ERROR;
    let fraction_digits =
        ucurr_get_default_fraction_digits_78(UnicodeString::get_buffer(currency), &raw mut status) as u32;
    // For missing currency codes, default to the most common, 2
    (if u_success(status) != 0 { fraction_digits } else { 2u32 }) as i32
}

pub unsafe fn is_a_to_z(ch: i8) -> bool { is_in_range_i32_i8(ascii_alpha_to_lower(ch as u32), b'a' as i8, b'z' as i8) }

/// https://tc39.es/ecma402/#sec-iswellformedcurrencycode
pub unsafe fn is_well_formed_currency_code(currency: *const basic_string<i8>) -> bool {
    // Verifies that the input is a well-formed ISO 4217 currency code.
    // https://tc39.es/ecma402/#sec-currency-codes
    // 2. If the number of elements in normalized is not 3, return false.
    if <basic_string<i8>>::length(currency) != 3 {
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
    is_a_to_z(*<basic_string<i8>>::index(currency, 0))
        && is_a_to_z(*<basic_string<i8>>::index(currency, 1))
        && is_a_to_z(*<basic_string<i8>>::index(currency, 2))
}

/// Return the style as a String.
pub unsafe fn style_as_string(isolate: *mut Isolate, style: Style) -> DirectHandle<String> {
    match style {
        Style::PERCENT => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::percent_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        Style::CURRENCY => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::currency_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        Style::UNIT => DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        Style::DECIMAL => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::decimal_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    }
}

/// Parse the 'currencyDisplay' from the skeleton.
pub unsafe fn currency_display_string(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-iso-code"
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"unit-width-iso-code".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-full-name;"
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"unit-width-full-name".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::name_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-narrow;
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"unit-width-narrow".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::narrow_symbol_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as "currency/TWD .00 rounding-mode-half-up"
    DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::symbol_string_2::<Isolate>(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>))
}

pub unsafe fn use_grouping_from_skeleton(
    isolate: *mut Isolate,
    skeleton: *const UnicodeString,
) -> DirectHandle<Object> {
    let factory = Isolate::factory(isolate);
    let start: i32 = {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), *USE_GROUPING_FROM_SKELETON_GROUP.p());
        UnicodeString::index_of(skeleton, t.live())
    };
    if start >= 0 {
        rt::object!(UnicodeString, check = temp_sub_string(skeleton, start.wrapping_add(6), i32::MAX));
        // Ex: skeleton as
        // .### rounding-mode-half-up group-off
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"off".as_ptr());
            UnicodeString::starts_with(check, t.live()) != 0
        } {
            return DirectHandle::<Object>::from_handle_false(FactoryBase::<Factory>::false_value(
                factory as *mut FactoryBase<Factory>,
            ));
        }
        // Ex: skeleton as
        // .### rounding-mode-half-up group-min2
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"min2".as_ptr());
            UnicodeString::starts_with(check, t.live()) != 0
        } {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::min2_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        // Ex: skeleton as
        // .### rounding-mode-half-up group-on-aligned
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"on-aligned".as_ptr());
            UnicodeString::starts_with(check, t.live()) != 0
        } {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::always_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
    }
    // Ex: skeleton as
    // .###
    DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::auto_string::<Isolate>(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>))
}

pub static USE_GROUPING_FROM_SKELETON_GROUP: rt::Global<*const i8> = rt::Global::new(c"group-".as_ptr());

/// Parse currency code from skeleton. For example, skeleton as
/// "currency/TWD .00 rounding-mode-half-up unit-width-full-name;"
pub unsafe fn currency_from_skeleton(ret: *mut UnicodeString, skeleton: *const UnicodeString) {
    let mut index: i32 = {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), CURRENCY_FROM_SKELETON_CURRENCY.p() as *const i8);
        UnicodeString::index_of(skeleton, t.live())
    };
    if index < 0 {
        construct_from_str_2(ret, rt::EMPTY.as_ptr());
        return;
    }
    index = index.wrapping_add(9);
    temp_sub_string(ret, skeleton, index, 3);
}

pub static CURRENCY_FROM_SKELETON_CURRENCY: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"currency/"));

impl JSNumberFormat {
    pub unsafe fn numbering_system_from_skeleton(ret: *mut UnicodeString, skeleton: *const UnicodeString) {
        let mut begin: i32 = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), NUMBERING_SYSTEM.p() as *const i8);
            UnicodeString::index_of(skeleton, t.live())
        };
        if begin < 0 {
            construct_from_str_2(ret, c"latn".as_ptr());
            return;
        }
        begin = begin.wrapping_add(17);
        let end: i32 = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c" ".as_ptr());
            UnicodeString::index_of_with_start(skeleton, t.live(), begin)
        };
        if end <= begin {
            temp_sub_string(ret, skeleton, begin, i32::MAX);
        } else {
            UnicodeString::temp_sub_string_between(ret, skeleton, begin, end);
        }
    }
}

pub static NUMBERING_SYSTEM: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"numbering-system/"));

/// Return CurrencySign as string based on skeleton.
pub unsafe fn currency_sign_string(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-always" OR
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-except-zero"
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"sign-accounting".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::accounting_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::standard_string::<Isolate>(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>))
}

/// Return UnitDisplay as string based on skeleton.
pub unsafe fn unit_display_string(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String> {
    // Ex: skeleton as
    // "unit/length-meter .### rounding-mode-half-up unit-width-full-name"
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"unit-width-full-name".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::long_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as
    // "unit/length-meter .### rounding-mode-half-up unit-width-narrow".
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"unit-width-narrow".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::narrow_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as
    // "unit/length-foot .### rounding-mode-half-up"
    DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>))
}

impl Intl {
    /// Parse Notation from skeleton.
    pub unsafe fn notation_from_skeleton(skeleton: *const UnicodeString) -> IntlNotation {
        // Ex: skeleton as
        // "scientific .### rounding-mode-half-up"
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"scientific".as_ptr());
            UnicodeString::index_of(skeleton, t.live()) >= 0
        } {
            return IntlNotation::SCIENTIFIC;
        }
        // Ex: skeleton as
        // "engineering .### rounding-mode-half-up"
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"engineering".as_ptr());
            UnicodeString::index_of(skeleton, t.live()) >= 0
        } {
            return IntlNotation::ENGINEERING;
        }
        // Ex: skeleton as
        // "compact-short .### rounding-mode-half-up" or
        // "compact-long .### rounding-mode-half-up
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"compact-".as_ptr());
            UnicodeString::index_of(skeleton, t.live()) >= 0
        } {
            return IntlNotation::COMPACT;
        }
        // Ex: skeleton as
        // "unit/length-foot .### rounding-mode-half-up"
        IntlNotation::STANDARD
    }

    pub unsafe fn notation_as_string(isolate: *mut Isolate, notation: IntlNotation) -> DirectHandle<String> {
        match notation {
            IntlNotation::SCIENTIFIC => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::scientific_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
            IntlNotation::ENGINEERING => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::engineering_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
            IntlNotation::COMPACT => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::compact_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            IntlNotation::STANDARD => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::standard_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
        }
    }

    /// Return CompactString as string based on skeleton.
    pub unsafe fn compact_display_string(
        isolate: *mut Isolate,
        skeleton: *const UnicodeString,
    ) -> DirectHandle<String> {
        // Ex: skeleton as
        // "compact-long .### rounding-mode-half-up"
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"compact-long".as_ptr());
            UnicodeString::index_of(skeleton, t.live()) >= 0
        } {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::long_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        // Ex: skeleton as
        // "compact-short .### rounding-mode-half-up"
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::short_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }
}

/// Return SignDisplay as string based on skeleton.
pub unsafe fn sign_display_string(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-never"
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"sign-never".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::never_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as
    // ".### rounding-mode-half-up sign-always" or
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-always"
    if {
        rt::temp!(t, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        construct_from_str_2(t.p(), c"sign-always".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
            || UnicodeString::index_of(skeleton, {
                construct_from_str_2(t_2.p(), c"sign-accounting-always".as_ptr());
                t_2.live()
            }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::always_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-except-zero" or
    // "currency/TWD .00 rounding-mode-half-up sign-except-zero"
    if {
        rt::temp!(t, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        construct_from_str_2(t.p(), c"sign-accounting-except-zero".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
            || UnicodeString::index_of(skeleton, {
                construct_from_str_2(t_2.p(), c"sign-except-zero".as_ptr());
                t_2.live()
            }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::except_zero_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    // Ex: skeleton as
    // ".### rounding-mode-half-up sign-negative" or
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-negative"
    if {
        rt::temp!(t, UnicodeString);
        rt::temp!(t_2, UnicodeString);
        construct_from_str_2(t.p(), c"sign-accounting-negative".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
            || UnicodeString::index_of(skeleton, {
                construct_from_str_2(t_2.p(), c"sign-negative".as_ptr());
                t_2.live()
            }) >= 0
    } {
        return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::negative_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    }
    DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::auto_string::<Isolate>(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase<Factory>))
}

impl JSNumberFormat {
    /// Return RoundingMode as string based on skeleton.
    pub unsafe fn rounding_mode_string(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String> {
        let start: i32 = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), *ROUNDING_MODE.p());
            UnicodeString::index_of(skeleton, t.live())
        };
        if start >= 0 {
            rt::object!(UnicodeString, check = temp_sub_string(skeleton, start.wrapping_add(14), i32::MAX));
            // Ex: skeleton as
            // .### rounding-mode-ceiling
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"ceiling".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::ceil_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-down
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"down".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::trunc_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-floor
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"floor".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::floor_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-half-ceiling
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"half-ceiling".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::half_ceil_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-half-down
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"half-down".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::half_trunc_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-half-floor
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"half-floor".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::half_floor_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-half-up
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"half-up".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::half_expand_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            }
            // Ex: skeleton as
            // .### rounding-mode-up
            if {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), c"up".as_ptr());
                UnicodeString::starts_with(check, t.live()) != 0
            } {
                return DirectHandle::from_handle_internalized_string(
                    FactoryBase::<Factory>::expand_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        // Ex: skeleton as
        // .###
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::half_even_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }
}

pub static ROUNDING_MODE: rt::Global<*const i8> = rt::Global::new(c"rounding-mode-".as_ptr());

impl JSNumberFormat {
    pub unsafe fn rounding_increment(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<Object> {
        let mut cur: i32 = {
            rt::temp!(t, UnicodeString);
            UnicodeString::construct_from_u16(
                t.p(),
                (const { &rt::utf16::<21>("precision-increment/") }).as_ptr() as *const [u16; 21],
            );
            UnicodeString::index_of(skeleton, t.live())
        };
        if cur < 0 {
            return DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
            ));
        }
        cur = cur.wrapping_add(20); // length of "precision-increment/"
        let mut increment: i32 = 0;
        while cur < UnicodeString::length(skeleton) {
            let c = UnicodeString::index(skeleton, cur);
            cur += 1;
            if c == 46 {
                continue;
            }
            if !is_decimal_digit(c as u32) {
                break;
            }
            increment = increment.wrapping_mul(10).wrapping_add(c as i32 - b'0' as i32);
        }
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            increment,
        ))
    }

    /// Return RoundingPriority as string based on skeleton.
    pub unsafe fn rounding_priority_string(
        isolate: *mut Isolate,
        skeleton: *const UnicodeString,
    ) -> DirectHandle<String> {
        let mut found: i32 = 0;
        // If #r or @r is followed by a SPACE or in the end of line.
        if {
            rt::temp!(t, UnicodeString);
            rt::temp!(t_2, UnicodeString);
            construct_from_str_2(t.p(), c"#r".as_ptr());
            found = UnicodeString::index_of(skeleton, t.live());
            found >= 0 || {
                construct_from_str_2(t_2.p(), c"@r".as_ptr());
                found = UnicodeString::index_of(skeleton, t_2.live());
                found
            } >= 0
        } {
            if found.wrapping_add(2) == UnicodeString::length(skeleton)
                || UnicodeString::index(skeleton, found.wrapping_add(2)) == b' ' as u16
            {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::more_precision_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            }
        }
        // If #s or @s is followed by a SPACE or in the end of line.
        if {
            rt::temp!(t, UnicodeString);
            rt::temp!(t_2, UnicodeString);
            construct_from_str_2(t.p(), c"#s".as_ptr());
            found = UnicodeString::index_of(skeleton, t.live());
            found >= 0 || {
                construct_from_str_2(t_2.p(), c"@s".as_ptr());
                found = UnicodeString::index_of(skeleton, t_2.live());
                found
            } >= 0
        } {
            if found.wrapping_add(2) == UnicodeString::length(skeleton)
                || UnicodeString::index(skeleton, found.wrapping_add(2)) == b' ' as u16
            {
                return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::less_precision_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            }
        }
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::auto_string::<Isolate>(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    /// Return trailingZeroDisplay as string based on skeleton.
    pub unsafe fn trailing_zero_display_string(
        isolate: *mut Isolate,
        skeleton: *const UnicodeString,
    ) -> DirectHandle<String> {
        let mut found: i32 = 0;
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"/w".as_ptr());
            found = UnicodeString::index_of(skeleton, t.live());
            found >= 0
        } {
            if found.wrapping_add(2) == UnicodeString::length(skeleton)
                || UnicodeString::index(skeleton, found.wrapping_add(2)) == b' ' as u16
            {
                return DirectHandle::from_handle_internalized_string(
                    FactoryBase::<Factory>::strip_if_integer_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::auto_string::<Isolate>(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    /// Helper functions shared with JSPluralRules.
    /// Return the minimum integer digits by counting the number of '0' after
    /// "integer-width/*" in the skeleton.
    /// Ex: Return 15 for skeleton as
    /// “currency/TWD .00 rounding-mode-half-up integer-width/*000000000000000”
    ///                                                                 1
    ///                                                        123456789012345
    /// Return default value as 1 if there are no "integer-width/*".
    pub unsafe fn minimum_integer_digits_from_skeleton(skeleton: *const UnicodeString) -> i32 {
        // count the number of 0 after "integer-width/*"
        rt::object!(UnicodeString, search = construct_from_str_2(c"integer-width/*".as_ptr()));
        let mut index = UnicodeString::index_of(skeleton, search);
        if index < 0 {
            // return 1 if cannot find it.
            return 1;
        }
        index = index.wrapping_add(UnicodeString::length(search));
        let mut matched: i32 = 0;
        while index < UnicodeString::length(skeleton) && UnicodeString::index(skeleton, index) == b'0' as u16 {
            matched = matched.wrapping_add(1);
            index += 1;
        }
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
        skeleton: *const UnicodeString,
        minimum: *mut i32,
        maximum: *mut i32,
    ) -> bool {
        let mut index: i32 = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c".".as_ptr());
            UnicodeString::index_of(skeleton, t.live())
        };
        if index < 0 {
            // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#precision
            // Note that the stem . is considered valid and is equivalent to
            // precision-integer.
            // Also, if there are "precision-increment/" but no "." we consider both
            // minimum and maximum fraction digits as 0.
            if {
                rt::temp!(t, UnicodeString);
                rt::temp!(t_2, UnicodeString);
                construct_from_str_2(t.p(), c"precision-integer".as_ptr());
                UnicodeString::index_of(skeleton, t.live()) >= 0
                    || UnicodeString::index_of(skeleton, {
                        construct_from_str_2(t_2.p(), c"precision-increment/".as_ptr());
                        t_2.live()
                    }) >= 0
            } {
                *maximum = 0;
                *minimum = 0;
                return true;
            }
            return false;
        }
        *minimum = 0;
        index = index.wrapping_add(1); // skip the '.'
        while index < UnicodeString::length(skeleton) && is_decimal_digit(UnicodeString::index(skeleton, index) as u32)
        {
            *minimum = (*minimum).wrapping_add(1);
            index += 1;
        }
        *maximum = *minimum;
        while index < UnicodeString::length(skeleton) && UnicodeString::index(skeleton, index) == b'#' as u16 {
            *maximum = (*maximum).wrapping_add(1);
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
        skeleton: *const UnicodeString,
        minimum: *mut i32,
        maximum: *mut i32,
    ) -> bool {
        let mut index: i32 = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"@".as_ptr());
            UnicodeString::index_of(skeleton, t.live())
        };
        if index < 0 {
            return false;
        }
        *minimum = 1;
        index = index.wrapping_add(1); // skip the first '@'
        while index < UnicodeString::length(skeleton) && UnicodeString::index(skeleton, index) == b'@' as u16 {
            *minimum = (*minimum).wrapping_add(1);
            index += 1;
        }
        *maximum = *minimum;
        while index < UnicodeString::length(skeleton) && UnicodeString::index(skeleton, index) == b'#' as u16 {
            *maximum = (*maximum).wrapping_add(1);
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
pub unsafe fn unit_from_skeleton(ret: *mut basic_string<i8>, skeleton: *const UnicodeString) {
    rt::object!(basic_string<i8>, str_ = <basic_string<i8>>::construct());
    <basic_string<i8>>::assign_str_str_2(str_, UnicodeString::to_utf8_string(skeleton, str_));
    let mut begin = <basic_string<i8>>::find_string_view(str_, *UNIT_FROM_SKELETON_SEARCH.p(), 0);
    if begin == usize::MAX {
        // Special case for "percent".
        if <basic_string<i8>>::find_str(str_, c"percent".as_ptr(), 0) != usize::MAX {
            <basic_string<i8>>::construct_with_s(ret, c"percent".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    // Find the end of the subtype.
    let mut end = <basic_string<i8>>::find_2(str_, b' ' as i8, begin);
    // Ex:
    // "unit/acre .### rounding-mode-half-up"
    //       b   e
    // Ex:
    // "unit/milliliter-per-acre .### rounding-mode-half-up"
    //       b                  e
    if end == usize::MAX {
        end = <basic_string<i8>>::size(str_);
    }
    <basic_string<i8>>::substr(ret, str_, begin, end.wrapping_sub(begin));
}

pub static UNIT_FROM_SKELETON_SEARCH: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"unit/".as_ptr(),
        __size: 5,
        _of: std::marker::PhantomData,
    });

pub unsafe fn style_from_skeleton(skeleton: *const UnicodeString) -> Style {
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"currency/".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return Style::CURRENCY;
    }
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"percent".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        // percent precision-integer rounding-mode-half-up scale/100
        if {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p(), c"scale/100".as_ptr());
            UnicodeString::index_of(skeleton, t.live()) >= 0
        } {
            return Style::PERCENT;
        } else {
            return Style::UNIT;
        }
    }
    // Before ICU68: "measure-unit/", since ICU68 "unit/"
    if {
        rt::temp!(t, UnicodeString);
        construct_from_str_2(t.p(), c"unit/".as_ptr());
        UnicodeString::index_of(skeleton, t.live()) >= 0
    } {
        return Style::UNIT;
    }
    Style::DECIMAL
}

impl JSNumberFormat {
    pub unsafe fn set_digit_options_to_formatter(
        ret: *mut UnlocalizedNumberFormatter,
        settings: *const UnlocalizedNumberFormatter,
        digit_options: *const NumberFormatDigitOptions,
    ) {
        rt::object!(
            UnlocalizedNumberFormatter,
            result = rounding_mode(
                settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                to_u_number_format_rounding_mode((*digit_options).rounding_mode)
            )
        );
        if (*digit_options).minimum_integer_digits > 1 {
            {
                let mut t = rt::room!(IntegerWidth);
                rt::temp!(t_2, UnlocalizedNumberFormatter);
                integer_width_2(t_2.p(), result as *const NumberFormatterSettings<UnlocalizedNumberFormatter>, {
                    t = rt::same_bytes(zero_fill_to((*digit_options).minimum_integer_digits));
                    &raw const t
                });
                assign_move_unlocalized_number_formatter(result, t_2.live());
            }
        }
        let mut precision: Precision = rt::same_bytes(unlimited());
        let mut relaxed = false;
        let on = (*digit_options).rounding_type;
        match on {
            RoundingType::SignificantDigits => {
                precision = rt::same_bytes(min_max_significant_digits(
                    (*digit_options).minimum_significant_digits,
                    (*digit_options).maximum_significant_digits,
                ));
            }
            RoundingType::FractionDigits => {
                precision = rt::same_bytes::<_, FractionPrecision>(min_max_fraction(
                    (*digit_options).minimum_fraction_digits,
                    (*digit_options).maximum_fraction_digits,
                ))
                .base;
            }
            RoundingType::MorePrecision | RoundingType::LessPrecision => {
                if on == RoundingType::MorePrecision {
                    relaxed = true;
                }
                precision = rt::same_bytes(with_significant_digits(
                    &rt::same_bytes::<_, FractionPrecision>(min_max_fraction(
                        (*digit_options).minimum_fraction_digits,
                        (*digit_options).maximum_fraction_digits,
                    )),
                    (*digit_options).minimum_significant_digits,
                    (*digit_options).maximum_significant_digits,
                    if relaxed { UNUM_ROUNDING_PRIORITY_RELAXED } else { UNUM_ROUNDING_PRIORITY_STRICT },
                ));
            }
        }
        if (*digit_options).rounding_increment != 1 {
            precision = rt::same_bytes(with_min_fraction(
                &rt::same_bytes::<_, IncrementPrecision>(increment_exact(
                    (*digit_options).rounding_increment as usize,
                    (*digit_options).maximum_fraction_digits.wrapping_neg() as i16,
                )),
                (*digit_options).minimum_fraction_digits,
            ));
        }
        if matches!((*digit_options).trailing_zero_display, TrailingZeroDisplay::StripIfInteger) {
            precision = rt::same_bytes(trailing_zero_display(&raw const precision, UNUM_TRAILING_ZERO_HIDE_IF_WHOLE));
        }
        precision_2(ret, result as *const NumberFormatterSettings<UnlocalizedNumberFormatter>, &raw const precision);
    }

    /// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
    /// static
    /// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
    pub unsafe fn resolved_options(isolate: *mut Isolate, number_format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            fmt = Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                Self::icu_number_formatter(number_format.arrow().arrow().arrow()).arrow()
            )
        );
        rt::object!(
            UnicodeString,
            skeleton = to_skeleton(
                ManagedPtr::<LocalizedNumberFormatter>::arrow(&raw mut fmt)
                    as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                &raw mut status
            )
        );
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String>::with_object(Self::locale(number_format.arrow().arrow().arrow()), isolate);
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

        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::locale_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(locale), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty(isolate, options, factory->locale_string(), locale, Just(kDontThrow)) .FromJust()");
        let mut numbering_system_string = DirectHandle::<String>::new();
        check!(
            Intl::to_string(isolate, numbering_system_ustr).to_handle_direct_handle(&raw mut numbering_system_string),
            c"Intl::ToString(isolate, numberingSystem_ustr) .ToHandle(&numberingSystem_string)"
        );
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numbering_system_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(numbering_system_string), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty(isolate, options, factory->numberingSystem_string(), numberingSystem_string, Just(kDontThrow)) .FromJust()");
        let style = style_from_skeleton(skeleton);
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(style_as_string(isolate, style)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->style_string(), StyleAsString(isolate, style), Just(kDontThrow)) .FromJust()");
        rt::object!(UnicodeString, currency_ustr = currency_from_skeleton(skeleton));
        if UnicodeString::is_empty(currency_ustr) == 0 {
            let mut currency_string = DirectHandle::<String>::new();
            check!(
                Intl::to_string(isolate, currency_ustr).to_handle_direct_handle(&raw mut currency_string),
                c"Intl::ToString(isolate, currency_ustr).ToHandle(&currency_string)"
            );
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::currency_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(currency_string), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty(isolate, options, factory->currency_string(), currency_string, Just(kDontThrow)) .FromJust()");
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::currency_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(currency_display_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->currencyDisplay_string(), CurrencyDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::currency_sign_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(currency_sign_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->currencySign_string(), CurrencySignString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        if matches!(style, Style::UNIT) {
            rt::object!(basic_string<i8>, unit = unit_from_skeleton(skeleton));
            if !<basic_string<i8>>::empty(unit) {
                check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(Isolate::factory(isolate) as *mut FactoryBase<Factory>, <basic_string<i8>>::c_str(unit), AllocationType::Young)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->unit_string(), isolate->factory()->NewStringFromAsciiChecked(unit.c_str()), Just(kDontThrow)) .FromJust()");
            }
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::unit_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(unit_display_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->unitDisplay_string(), UnitDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minimum_integer_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, Self::minimum_integer_digits_from_skeleton(skeleton))), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumIntegerDigits_string(), factory->NewNumberFromInt(MinimumIntegerDigitsFromSkeleton(skeleton)), Just(kDontThrow)) .FromJust()");
        let mut mnsd: i32 = 0;
        let mut mxsd: i32 = 0;
        let mut mnfd: i32 = 0;
        let mut mxfd: i32 = 0;
        if Self::fraction_digits_from_skeleton(skeleton, &raw mut mnfd, &raw mut mxfd) {
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minimum_fraction_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, mnfd)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumFractionDigits_string(), factory->NewNumberFromInt(mnfd), Just(kDontThrow)) .FromJust()");
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::maximum_fraction_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, mxfd)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->maximumFractionDigits_string(), factory->NewNumberFromInt(mxfd), Just(kDontThrow)) .FromJust()");
        }
        if Self::significant_digits_from_skeleton(skeleton, &raw mut mnsd, &raw mut mxsd) {
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minimum_significant_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, mnsd)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumSignificantDigits_string(), factory->NewNumberFromInt(mnsd), Just(kDontThrow)) .FromJust()");
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::maximum_significant_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, mxsd)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->maximumSignificantDigits_string(), factory->NewNumberFromInt(mxsd), Just(kDontThrow)) .FromJust()");
        }
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::use_grouping_string::<Isolate>(factory as *mut FactoryBase<Factory>)), use_grouping_from_skeleton(isolate, skeleton), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->useGrouping_string(), UseGroupingFromSkeleton(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        let notation = Intl::notation_from_skeleton(skeleton);
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::notation_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Intl::notation_as_string(isolate, notation)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
        // Only output compactDisplay when notation is compact.
        if matches!(notation, IntlNotation::COMPACT) {
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::compact_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Intl::compact_display_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::sign_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(sign_display_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->signDisplay_string(), SignDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_increment_string::<Isolate>(factory as *mut FactoryBase<Factory>)), Self::rounding_increment(isolate, skeleton), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_mode_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Self::rounding_mode_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_priority_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Self::rounding_priority_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::trailing_zero_display_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(Self::trailing_zero_display_string(isolate, skeleton)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        options
    }

    /// https://tc39.es/ecma402/#sec-unwrapnumberformat
    pub unsafe fn unwrap_number_format(
        isolate: *mut Isolate,
        format_holder: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        // old code copy from NumberFormat::Unwrap that has no spec comment and
        // compiled but fail unit tests.
        let native_context = DirectHandle::<Context>::with_object(
            <Tagged<Context>>::from_tagged::<NativeContext>(Context::native_context(Isolate::context(isolate).arrow())),
            isolate,
        );
        let constructor = DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::intl_number_format_function(native_context.arrow().arrow().arrow()),
            ),
            isolate,
        );
        let mut object = DirectHandle::<Object>::new();
        if !Intl::legacy_unwrap_receiver(
            isolate,
            format_holder,
            constructor,
            is_js_number_format_heap_object(format_holder.deref().base),
        )
        .to(&raw mut object)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. If ... or nf does not have an [[InitializedNumberFormat]] internal slot,
        // then
        if !is_js_number_format(object.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_and_args_string::<DirectHandle<JSReceiver>, JSReceiver>(
                        Isolate::factory(isolate),
                        MessageTemplate::IncompatibleMethodReceiver,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"UnwrapNumberFormat".as_ptr(),
                            AllocationType::Young,
                        ),
                        format_holder,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Return nf.
        MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(object))
    }

    /// https://tc39.es/ecma402/#sec-initializenumberformat
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::from_direct_handle(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !coerce_options_to_object(isolate, options_obj, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. Let opt be a new Record.
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        rt::object!(basic_string<i8>, numbering_system_str = <basic_string<i8>>::construct());
        // 6. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        let maybe_numbering_system =
            Intl::get_numbering_system_isolate(isolate, options, service, numbering_system_str);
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
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, SetStringString);
            rt::temp!(t_3, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_3.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct_with_il_string_2(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                <basic_string<i8>>::construct_with_s(
                                    t.p() as *mut basic_string<i8>,
                                    c"nu".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 1,
                        },
                        rt::zeroed!(less<basic_string<i8>>),
                    );
                    t_2.live()
                },
            );
            !Maybe::<ResolvedLocale>::to_ptr(t_3.live(), r)
        } {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        let mut status = U_ZERO_ERROR;
        if Maybe::<bool>::from_just(&raw const maybe_numbering_system) {
            let nu_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"nu\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(nu_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && !eq(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                        &raw const nu_extension_it,
                    ))
                    .second,
                    numbering_system_str,
                )
                && Intl::is_valid_numbering_system(numbering_system_str)
            {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // 9. Set numberFormat.[[Locale]] to r.[[locale]].
        rt::object!(Maybe<basic_string<i8>>, maybe_locale_str = Intl::to_language_tag(icu_locale));
        if Maybe::<basic_string<i8>>::is_empty_2(maybe_locale_str) {
            return MaybeDirectHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, basic_string<i8>);
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str({
                    Maybe::<basic_string<i8>>::from_just_2(t.p(), maybe_locale_str);
                    t.live()
                }),
                AllocationType::Young,
            ))
        };
        if Maybe::<bool>::from_just(&raw const maybe_numbering_system)
            && Intl::is_valid_numbering_system(numbering_system_str)
        {
            set_unicode_keyword_value(
                icu_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                    *v
                },
                StringPiece::from_string(numbering_system_str),
                &raw mut status,
            );
        }
        rt::object!(basic_string<i8>, numbering_system = Intl::get_numbering_system(icu_locale));
        // 11. Let dataLocale be r.[[dataLocale]].

        rt::local!(settings, UnlocalizedNumberFormatter);
        {
            rt::temp!(t, UnlocalizedNumberFormatter);
            *t.p() = rt::zeroed!(UnlocalizedNumberFormatter);
            UnlocalizedNumberFormatter::construct(t.p());
            rounding_mode_mut_2(
                settings,
                t.live() as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                UNUM_ROUND_HALFUP,
            );
        }
        let _settings = rt::guard(settings);
        // For 'latn' numbering system, skip the adoptSymbols which would cause
        // 10.1%-13.7% of regression of JSTests/Intl-NewIntlNumberFormat
        // See crbug/1052751 so we skip calling adoptSymbols and depending on the
        // default instead.
        if !<basic_string<i8>>::empty(numbering_system) && !eq_str(numbering_system, c"latn".as_ptr()) {
            {
                rt::temp!(t, UnlocalizedNumberFormatter);
                adopt_symbols_2(
                    t.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    create_instance_by_name(<basic_string<i8>>::c_str(numbering_system), &raw mut status),
                );
                assign_move_unlocalized_number_formatter(settings, t.live());
            }
        }
        // ==== Start SetNumberFormatUnitOptions ====
        // 3. Let style be ? GetOption(options, "style", "string",  « "decimal",
        // "percent", "currency", "unit" », "decimal").

        let maybe_style = get_string_option_string_view_style(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                *const [basic_string_view<i8, CharTraitsI8>; 4],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"decimal".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"percent".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"currency".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unit".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<Style, *const Style>::from_array_arr::<4>(&array::<Style, 4> {
                __elems: [Style::DECIMAL, Style::PERCENT, Style::CURRENCY, Style::UNIT],
            }),
            optional::<Style>::from_v(Style::DECIMAL),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style = Maybe::<Style>::from_just(&raw const maybe_style);
        // 4. Set intlObj.[[Style]] to style.

        // 5. Let currency be ? GetOption(options, "currency", "string", undefined,
        // undefined).
        let mut currency_str = DirectHandle::<String>::new();
        let found_currency = get_string_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::currency_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut currency_str,
        );
        maybe_return!(found_currency, MaybeDirectHandle::<Self>::new());
        rt::object!(basic_string<i8>, currency = <basic_string<i8>>::construct());
        // 6. If currency is not undefined, then
        if Maybe::<bool>::from_just(&raw const found_currency) {
            {
                rt::temp!(t, basic_string<i8>);
                String::to_std_string(t.p(), currency_str.arrow().arrow().arrow());
                <basic_string<i8>>::assign_move(currency, t.live());
            }
            // 6. a. If the result of IsWellFormedCurrencyCode(currency) is false,
            // throw a range_error exception.
            if !is_well_formed_currency_code(currency) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_handle::<DirectHandle<String>, String>(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            Factory::new_string_from_static_chars::<14>(
                                factory,
                                rt::literal(b"currency code\0"),
                                AllocationType::Young,
                            ),
                            currency_str,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else {
            // 7. If style is "currency" and currency is undefined, throw a TypeError
            // exception.
            if matches!(style, Style::CURRENCY) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CurrencyCode)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 8. Let currencyDisplay be ? GetOption(options, "currencyDisplay",
        // "string", « "code",  "symbol", "name", "narrowSymbol" », "symbol").
        let maybe_currency_display = get_string_option_string_view_currency_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::currency_display_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                *const [basic_string_view<i8, CharTraitsI8>; 4],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"code".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"symbol".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"name".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"narrowSymbol".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<CurrencyDisplay, *const CurrencyDisplay>::from_array_arr::<4>(&array::<CurrencyDisplay, 4> {
                __elems: [
                    CurrencyDisplay::CODE,
                    CurrencyDisplay::SYMBOL,
                    CurrencyDisplay::NAME,
                    CurrencyDisplay::NARROW_SYMBOL,
                ],
            }),
            optional::<CurrencyDisplay>::from_v(CurrencyDisplay::SYMBOL),
        );
        maybe_return!(maybe_currency_display, MaybeDirectHandle::<Self>::new());
        let currency_display = Maybe::<CurrencyDisplay>::from_just(&raw const maybe_currency_display);
        // 9. Let currencySign be ? GetOption(options, "currencySign", "string", «
        // "standard",  "accounting" », "standard").
        let maybe_currency_sign = get_string_option_string_view_currency_sign(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::currency_sign_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"standard".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"accounting".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<CurrencySign, *const CurrencySign>::from_array_arr::<2>(&array::<CurrencySign, 2> {
                __elems: [CurrencySign::STANDARD, CurrencySign::ACCOUNTING],
            }),
            optional::<CurrencySign>::from_v(CurrencySign::STANDARD),
        );
        maybe_return!(maybe_currency_sign, MaybeDirectHandle::<Self>::new());
        let currency_sign = Maybe::<CurrencySign>::from_just(&raw const maybe_currency_sign);
        // 10. Let unit be ? GetOption(options, "unit", "string", undefined,
        // undefined).
        let mut unit_str = DirectHandle::<String>::new();
        let found_unit = get_string_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            &raw mut unit_str,
        );
        maybe_return!(found_unit, MaybeDirectHandle::<Self>::new());
        rt::object!(unit_pair = pair::<MeasureUnit, MeasureUnit>::construct());
        // 11. If unit is not undefined, then
        if Maybe::<bool>::from_just(&raw const found_unit) {
            rt::object!(basic_string<i8>, unit_stdstr = String::to_std_string(unit_str.arrow().arrow().arrow()));
            // 11.a If the result of is_well_formed_unit_identifier(unit) is false, throw a
            // range_error exception.
            rt::object!(
                MaybeMeasureUnit,
                maybe_wellformed_unit =
                    is_well_formed_unit_identifier(isolate, <basic_string<i8>>::to_string_view(unit_stdstr))
            );
            if MaybeMeasureUnit::is_nothing_2(maybe_wellformed_unit) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_handle::<DirectHandle<String>, String>(
                            Isolate::factory(isolate),
                            MessageTemplate::InvalidUnit,
                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                factory as *mut FactoryBase<Factory>,
                                service,
                                AllocationType::Young,
                            ),
                            unit_str,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            {
                rt::temp!(t, pair<MeasureUnit, MeasureUnit>);
                MaybeMeasureUnit::from_just_2(t.p(), maybe_wellformed_unit);
                pair::<MeasureUnit, MeasureUnit>::assign_move_measure_unit(unit_pair, t.live());
            }
        } else {
            // 12. If style is "unit" and unit is undefined, throw a TypeError
            // exception.
            if matches!(style, Style::UNIT) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_and_args_internalized_string_string(
                            Isolate::factory(isolate),
                            MessageTemplate::InvalidUnit,
                            FactoryBase::<Factory>::new_string_from_ascii_checked(
                                factory as *mut FactoryBase<Factory>,
                                service,
                                AllocationType::Young,
                            ),
                            FactoryBase::<Factory>::empty_string(factory as *mut FactoryBase<Factory>),
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 13. Let unitDisplay be ? GetOption(options, "unitDisplay", "string", «
        // "short", "narrow", "long" »,  "short").
        let maybe_unit_display = get_string_option_string_view_unit_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::unit_display_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"narrow".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<UnitDisplay, *const UnitDisplay>::from_array_arr::<3>(&array::<UnitDisplay, 3> {
                __elems: [UnitDisplay::SHORT, UnitDisplay::NARROW, UnitDisplay::LONG],
            }),
            optional::<UnitDisplay>::from_v(UnitDisplay::SHORT),
        );
        maybe_return!(maybe_unit_display, MaybeDirectHandle::<Self>::new());
        let unit_display = Maybe::<UnitDisplay>::from_just(&raw const maybe_unit_display);
        // 14. If style is "currency", then
        rt::object!(currency_ustr = UnicodeString::construct());
        if matches!(style, Style::CURRENCY) {
            // 14.a. If currency is undefined, throw a type_error exception.
            if !Maybe::<bool>::from_just(&raw const found_currency) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::CurrencyCode)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // 14.a. Let currency be the result of converting currency to upper case as
            //    specified in 6.1
            transform_i8_fn(
                <basic_string<i8>>::begin(currency),
                <basic_string<i8>>::end(currency),
                <basic_string<i8>>::begin(currency),
                Some(toupper),
            );
            {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), <basic_string<i8>>::c_str(currency));
                assign_move_unicode_string(currency_ustr, t.live());
            }
            // 14.b. Set numberFormat.[[Currency]] to currency.
            if UnicodeString::is_empty(currency_ustr) == 0 {
                let mut currency_string = DirectHandle::<String>::new();
                if !Intl::to_string(isolate, currency_ustr).to_direct_handle(&raw mut currency_string) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                {
                    rt::temp!(t, ConstChar16Ptr);
                    rt::temp!(t_2, CurrencyUnit);
                    rt::temp!(t_3, UnlocalizedNumberFormatter);
                    unit_2(t_3.p(), settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>, {
                        construct_with_iso_code(
                            t_2.p(),
                            {
                                *t.p() = ConstChar16Ptr::new(UnicodeString::get_buffer(currency_ustr));
                                t.live()
                            },
                            &raw mut status,
                        );
                        t_2.live()
                    }
                        as *const MeasureUnit);
                    assign_move_unlocalized_number_formatter(settings, t_3.live());
                }
                // 14.c Set intlObj.[[CurrencyDisplay]] to currencyDisplay.
                // The default unitWidth is SHORT in ICU and that mapped from
                // Symbol so we can skip the setting for optimization.
                if !matches!(currency_display, CurrencyDisplay::SYMBOL) {
                    {
                        rt::temp!(t, UnlocalizedNumberFormatter);
                        unit_width(
                            t.p(),
                            settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                            to_u_number_unit_width(currency_display),
                        );
                        assign_move_unlocalized_number_formatter(settings, t.live());
                    }
                }
            }
        }
        // 15. If style is "unit", then
        if matches!(style, Style::UNIT) {
            // Track newer style "unit".
            Isolate::count_usage(isolate, UseCounterFeature::NumberFormatStyleUnit);
            rt::object!(MeasureUnit, none = construct_8());
            // 13.b Set intlObj.[[Unit]] to unit.
            if MeasureUnit::ne(&raw const (*unit_pair).first, none as *const UObject) {
                {
                    rt::temp!(t, UnlocalizedNumberFormatter);
                    unit_2(
                        t.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        &raw const (*unit_pair).first,
                    );
                    assign_move_unlocalized_number_formatter(settings, t.live());
                }
            }
            if MeasureUnit::ne(&raw const (*unit_pair).second, none as *const UObject) {
                {
                    rt::temp!(t, UnlocalizedNumberFormatter);
                    per_unit(
                        t.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        &raw const (*unit_pair).second,
                    );
                    assign_move_unlocalized_number_formatter(settings, t.live());
                }
            }
            // The default unitWidth is SHORT in ICU and that mapped from
            // Symbol so we can skip the setting for optimization.
            if !matches!(unit_display, UnitDisplay::SHORT) {
                {
                    rt::temp!(t, UnlocalizedNumberFormatter);
                    unit_width(
                        t.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        to_u_number_unit_width_unit_display(unit_display),
                    );
                    assign_move_unlocalized_number_formatter(settings, t.live());
                }
            }
        }
        // === End of SetNumberFormatUnitOptions

        if matches!(style, Style::PERCENT) {
            {
                rt::temp!(t, MeasureUnit);
                rt::temp!(t_2, UnlocalizedNumberFormatter);
                rt::temp!(t_3, Scale);
                rt::temp!(t_4, UnlocalizedNumberFormatter);
                scale_mut(
                    t_4.p(),
                    {
                        unit_2(t_2.p(), settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>, {
                            get_percent(t.p());
                            t.live()
                        });
                        t_2.live()
                    } as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    {
                        power_of_ten(t_3.p(), 2);
                        t_3.live()
                    },
                );
                assign_move_unlocalized_number_formatter(settings, t_4.live());
            }
        }
        let mut notation = IntlNotation::STANDARD;
        // xx. Let notation be ? GetOption(options, "notation", "string", «
        // "standard", "scientific",  "engineering", "compact" », "standard").
        if !Maybe::<IntlNotation>::to(
            &get_string_option_string_view_intl_notation(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::notation_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                service,
                SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                    *const [basic_string_view<i8, CharTraitsI8>; 4],
                    basic_string_view<i8, CharTraitsI8>,
                >(&[
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"standard".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"scientific".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"engineering".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"compact".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ])),
                span::<IntlNotation, *const IntlNotation>::from_array_arr::<4>(&array::<IntlNotation, 4> {
                    __elems: [
                        IntlNotation::STANDARD,
                        IntlNotation::SCIENTIFIC,
                        IntlNotation::ENGINEERING,
                        IntlNotation::COMPACT,
                    ],
                }),
                optional::<IntlNotation>::from_v(IntlNotation::STANDARD),
            ),
            &raw mut notation,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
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
        if Maybe::<NumberFormatDigitOptions>::is_empty_2(&raw const maybe_digit_options) {
            return MaybeDirectHandle::<Self>::from_direct_handle(DirectHandle::<Self>::new());
        }
        let digit_options = Maybe::<NumberFormatDigitOptions>::from_just_3(&raw const maybe_digit_options);
        // 13. If roundingIncrement is not 1, set mxfdDefault to mnfdDefault.
        if digit_options.rounding_increment != 1 {
            mxfd_default = mnfd_default;
        }
        // 14. Set intlObj.[[RoundingIncrement]] to roundingIncrement.

        // 15. Set intlObj.[[RoundingMode]] to roundingMode.

        // 16. Set intlObj.[[TrailingZeroDisplay]] to trailingZeroDisplay.
        {
            rt::temp!(t, UnlocalizedNumberFormatter);
            Self::set_digit_options_to_formatter(t.p(), settings, &raw const digit_options);
            assign_move_unlocalized_number_formatter(settings, t.live());
        }
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = get_string_option_string_view_compact_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::compact_display_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<CompactDisplay, *const CompactDisplay>::from_array_arr::<2>(&array::<CompactDisplay, 2> {
                __elems: [CompactDisplay::SHORT, CompactDisplay::LONG],
            }),
            optional::<CompactDisplay>::from_v(CompactDisplay::SHORT),
        );
        maybe_return!(maybe_compact_display, MaybeDirectHandle::<Self>::new());
        let compact_display = Maybe::<CompactDisplay>::from_just(&raw const maybe_compact_display);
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
            c"useGrouping".as_ptr(),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"min2".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"auto".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"always".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<UseGrouping, *const UseGrouping>::from_array_arr::<3>(&array::<UseGrouping, 3> {
                __elems: [UseGrouping::MIN2, UseGrouping::AUTO, UseGrouping::ALWAYS],
            }),
            /* trueValue */ UseGrouping::ALWAYS,
            /* falseValue */ UseGrouping::OFF,
            default_use_grouping,
        ); // fallbackValue
        maybe_return!(maybe_use_grouping, MaybeDirectHandle::<Self>::new());
        let use_grouping = Maybe::<UseGrouping>::from_just(&raw const maybe_use_grouping);
        // 31. Set numberFormat.[[UseGrouping]] to useGrouping.
        if !matches!(use_grouping, UseGrouping::AUTO) {
            {
                rt::temp!(t, UnlocalizedNumberFormatter);
                grouping_2(
                    t.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    to_u_number_grouping_strategy(use_grouping),
                );
                assign_move_unlocalized_number_formatter(settings, t.live());
            }
        }
        // 32. Let signDisplay be ? GetOption(options, "signDisplay", "string", «
        // "auto", "never", "always",  "exceptZero", "negative" », "auto").
        let maybe_sign_display = get_string_option_string_view_sign_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::sign_display_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<5>(&to_array_5::<
                *const [basic_string_view<i8, CharTraitsI8>; 5],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"auto".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"never".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"always".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"exceptZero".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"negative".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<SignDisplay, *const SignDisplay>::from_array_arr::<5>(&array::<SignDisplay, 5> {
                __elems: [
                    SignDisplay::AUTO,
                    SignDisplay::NEVER,
                    SignDisplay::ALWAYS,
                    SignDisplay::EXCEPT_ZERO,
                    SignDisplay::NEGATIVE,
                ],
            }),
            optional::<SignDisplay>::from_v(SignDisplay::AUTO),
        );
        maybe_return!(maybe_sign_display, MaybeDirectHandle::<Self>::new());
        let sign_display = Maybe::<SignDisplay>::from_just(&raw const maybe_sign_display);
        // 33. Set numberFormat.[[SignDisplay]] to signDisplay.
        // The default sign in ICU is UNUM_SIGN_AUTO which is mapped from
        // SignDisplay::AUTO and CurrencySign::STANDARD so we can skip setting
        // under that values for optimization.
        if !matches!(sign_display, SignDisplay::AUTO) || !matches!(currency_sign, CurrencySign::STANDARD) {
            {
                rt::temp!(t, UnlocalizedNumberFormatter);
                sign_2(
                    t.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    to_u_number_sign_display(sign_display, currency_sign),
                );
                assign_move_unlocalized_number_formatter(settings, t.live());
            }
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
        rt::object!(LocalizedNumberFormatter, fmt = locale(settings, icu_locale));
        let managed_number_formatter = Managed::<LocalizedNumberFormatter>::from(
            isolate,
            0,
            make_shared::<*mut LocalizedNumberFormatter, LocalizedNumberFormatter, *mut LocalizedNumberFormatter>(fmt),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let number_format = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
        ));
        Self::set_locale(
            number_format.arrow().arrow().arrow(),
            locale_str.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_number_formatter(
            number_format.arrow().arrow().arrow(),
            managed_number_formatter.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_bound_format(
            number_format.arrow().arrow().arrow(),
            TaggedJSFunctionUndefined::from_tagged::<Undefined>(
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 31. Return numberFormat.
        MaybeDirectHandle::from_direct_handle(number_format)
    }
}

impl Make for JSNumberFormat {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSNumberFormat> {
        JSNumberFormat::make(isolate, map, locales, options_obj, service)
    }
}

/// TODO(567827593): Remove once fixed in ICU.
pub const MAX_ICU_FORMATTED_DIGITS: u32 = 999_000;

pub unsafe fn exceeds_max_icu_formatted_digits(string: DirectHandle<String>) -> bool {
    String::length(string.arrow().arrow().arrow()) > MAX_ICU_FORMATTED_DIGITS
}

pub unsafe fn signed_string_length_string_direct_handle(string: DirectHandle<String>) -> i32 {
    let unsigned_length = String::length(string.arrow().arrow().arrow());
    sbxcheck_le!(unsigned_length, c"unsigned_length <= String::kMaxLength");
    unsigned_length as i32
}

pub unsafe fn signed_string_length_string_handle(string: Handle<String>) -> i32 {
    let unsigned_length = String::length(string.arrow().arrow());
    sbxcheck_le!(unsigned_length, c"unsigned_length <= String::kMaxLength");
    unsigned_length as i32
}

pub unsafe fn format_decimal_string(
    ret: *mut FormattedNumber,
    isolate: *mut Isolate,
    lfmt: *const LocalizedNumberFormatter,
    mut string: Handle<String>,
    status: *mut UErrorCode,
) {
    string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
    if exceeds_max_icu_formatted_digits(DirectHandle::<String>::from_handle(string)) {
        *status = U_ILLEGAL_ARGUMENT_ERROR;
        *ret = FormattedNumber::new();
        return;
    }
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, string.arrow().arrow(), &raw const no_gc);
    let length = signed_string_length_string_handle(string);
    if FlatContent::is_one_byte(&raw const flat) {
        let char_buffer = FlatContent::to_one_byte_vector(&raw const flat).begin() as *const i8;
        format_decimal(ret, lfmt, StringPiece::with_offset(char_buffer, length), status);
        return;
    }
    rt::object!(basic_string<i8>, converted = String::to_std_string(string.arrow().arrow()));
    format_decimal(ret, lfmt, StringPiece::from_string(converted), status);
}

impl IntlMathematicalValue {
    pub unsafe fn is_nan(this: *const Self) -> bool { is_nan((*this).value.deref_object()) }

    pub unsafe fn to_string(this: *const Self, isolate: *mut Isolate) -> MaybeHandle<String> {
        if is_number((*this).value.deref_object()) {
            return MaybeHandle::from_handle::<String>(FactoryBase::<Factory>::number_to_string_with_number(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Object>::from_handle((*this).value),
                NumberCacheMode::Both,
            ));
        }
        if is_bigint((*this).value.deref_object()) {
            return BigInt::to_string(
                isolate,
                DirectHandle::<BigInt>::from_handle(cast::<Handle<Object>, Handle<BigInt>, BigInt, Object>(
                    (*this).value,
                )),
                10,
                ShouldThrow::ThrowOnError,
            );
        }
        MaybeHandle::from_handle::<String>(cast::<Handle<Object>, Handle<String>, String, Object>((*this).value))
    }
}

pub unsafe fn icu_format_number(
    ret: *mut Maybe<FormattedNumber>,
    isolate: *mut Isolate,
    lfmt: *const LocalizedNumberFormatter,
    numeric_obj: Handle<Object>,
) {
    rt::scoped!(FormattedNumber, formatted = FormattedNumber::new());
    // If it is BigInt, handle it differently.
    let mut status = U_ZERO_ERROR;
    if is_bigint(numeric_obj.deref_object()) {
        let big_int = cast::<Handle<Object>, Handle<BigInt>, BigInt, Object>(numeric_obj);
        let mut big_int_string = Handle::<String>::new();
        if !BigInt::to_string(isolate, DirectHandle::<BigInt>::from_handle(big_int), 10, ShouldThrow::ThrowOnError)
            .to(&raw mut big_int_string)
        {
            *ret = Maybe::<FormattedNumber>::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if exceeds_max_icu_formatted_digits(DirectHandle::<String>::from_handle(big_int_string)) {
            throw_new_error_4!(isolate, ret);
        }
        big_int_string = String::flatten_isolate_string_handle(isolate, big_int_string, AllocationType::Young);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat, big_int_string.arrow().arrow(), &raw const no_gc);
        let length = signed_string_length_string_handle(big_int_string);
        let char_buffer = FlatContent::to_one_byte_vector(&raw const flat).begin() as *const i8;
        {
            rt::temp!(t, FormattedNumber);
            format_decimal(t.p(), lfmt, StringPiece::with_offset(char_buffer, length), &raw mut status);
            assign_move_formatted_number(&raw mut formatted, t.live());
        }
    } else if is_string(numeric_obj.deref_object()) {
        // TODO(ftang) Correct the handling of string after the resolution of
        // https://github.com/tc39/proposal-intl-numberformat-v3/pull/82
        let string = DirectHandle::<String>::from_handle(String::flatten_isolate_string_handle(
            isolate,
            cast::<Handle<Object>, Handle<String>, String, Object>(numeric_obj),
            AllocationType::Young,
        ));
        if exceeds_max_icu_formatted_digits(string) {
            throw_new_error_4!(isolate, ret);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
        let length = signed_string_length_string_direct_handle(string);
        if FlatContent::is_one_byte(&raw const flat) {
            let char_buffer = FlatContent::to_one_byte_vector(&raw const flat).begin() as *const i8;
            {
                rt::temp!(t, FormattedNumber);
                format_decimal(t.p(), lfmt, StringPiece::with_offset(char_buffer, length), &raw mut status);
                assign_move_formatted_number(&raw mut formatted, t.live());
            }
        } else {
            // We may have two bytes string such as "漢 123456789".substring(2)
            // The value will be "123456789" only in ASCII range, but encoded
            // in two bytes string.
            // ICU accepts UTF8 string, so if the source is two-byte encoded,
            // copy into a UTF8 string via to_std_string.
            rt::object!(basic_string<i8>, std_string = String::to_std_string(string.arrow().arrow().arrow()));
            {
                rt::temp!(t, FormattedNumber);
                format_decimal(t.p(), lfmt, StringPiece::from_string(std_string), &raw mut status);
                assign_move_formatted_number(&raw mut formatted, t.live());
            }
        }
    } else {
        let number: f64 = if is_nan(numeric_obj.deref_object()) {
            f64::NAN
        } else {
            Object::number_value_object(numeric_obj.deref_object())
        };
        {
            rt::temp!(t, FormattedNumber);
            format_double(t.p(), lfmt, number, &raw mut status);
            assign_move_formatted_number(&raw mut formatted, t.live());
        }
    }
    if u_failure(status) != 0 {
        // This happen because of icu data trimming trim out "unit".
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8641
        throw_new_error_4!(isolate, ret);
    }
    just_move_formatted_number(ret, &raw mut formatted);
}

impl IntlMathematicalValue {
    pub unsafe fn format_numeric(
        ret: *mut Maybe<FormattedNumber>,
        isolate: *mut Isolate,
        lfmt: *const LocalizedNumberFormatter,
        x: *const Self,
    ) {
        if is_string((*x).value.deref_object()) {
            let mut string = Handle::<String>::new();
            if !Self::to_string(x, isolate).to(&raw mut string) {
                *ret = Maybe::<FormattedNumber>::from_null_maybe_type(NULL_MAYBE);
                return;
            }
            let mut status = U_ZERO_ERROR;
            rt::object!(FormattedNumber, result = format_decimal_string(isolate, lfmt, string, &raw mut status));
            if u_failure(status) != 0 {
                throw_new_error_4!(isolate, ret);
            }
            just_move_formatted_number(ret, result);
            return;
        }
        check!(
            is_number((*x).value.deref_object()) || is_bigint((*x).value.deref_object()),
            c"IsNumber(*x.value_) || IsBigInt(*x.value_)"
        );
        icu_format_number(ret, isolate, lfmt, (*x).value);
    }

    pub unsafe fn format_range(
        ret: *mut Maybe<FormattedNumberRange>,
        isolate: *mut Isolate,
        number_range_format: *const LocalizedNumberRangeFormatter,
        x: *const Self,
        y: *const Self,
    ) {
        rt::object!(Formattable, x_formatable = construct_5());
        if {
            rt::temp!(t, Maybe<Formattable>);
            Self::to_formattable(t.p(), x, isolate);
            !Maybe::<Formattable>::to_formattable(t.live(), x_formatable)
        } {
            *ret = Maybe::<FormattedNumberRange>::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        rt::object!(Formattable, y_formatable = construct_5());
        if {
            rt::temp!(t, Maybe<Formattable>);
            Self::to_formattable(t.p(), y, isolate);
            !Maybe::<Formattable>::to_formattable(t.live(), y_formatable)
        } {
            *ret = Maybe::<FormattedNumberRange>::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        let mut status = U_ZERO_ERROR;
        rt::object!(
            FormattedNumberRange,
            result = format_formattable_range(number_range_format, x_formatable, y_formatable, &raw mut status)
        );
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<FormattedNumberRange>::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        just_move_formatted_number_range(ret, result);
    }
}

/// Return the index of the end of leading white space or line terminator
/// and the index of the start of trailing white space or line terminator.
pub unsafe fn find_leading_and_trailing_white_space_or_line_terminator_u8(src: ConstVector<u8>) -> pair<i32, i32> {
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
    pair::<i32, i32>::from_pair_move_usize(make_pair::<usize, usize>(leading_end, trailing_start))
}

pub unsafe fn find_leading_and_trailing_white_space_or_line_terminator_u16(src: ConstVector<u16>) -> pair<i32, i32> {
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
    pair::<i32, i32>::from_pair_move_usize(make_pair::<usize, usize>(leading_end, trailing_start))
}

pub unsafe fn trim_white_space_or_line_terminator(isolate: *mut Isolate, mut string: Handle<String>) -> Handle<String> {
    string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
    let mut whitespace_offsets = pair::<i32, u32>::new_i32();
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat, string.arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const flat) {
            pair::<i32, u32>::assign_move_(
                &raw mut whitespace_offsets,
                &mut find_leading_and_trailing_white_space_or_line_terminator_u8(FlatContent::to_one_byte_vector(
                    &raw const flat,
                )),
            );
        } else {
            pair::<i32, u32>::assign_move_(
                &raw mut whitespace_offsets,
                &mut find_leading_and_trailing_white_space_or_line_terminator_u16(FlatContent::to_uc16_vector(
                    &raw const flat,
                )),
            );
        }
    }
    if whitespace_offsets.first == 0 && String::length(string.arrow().arrow()) == whitespace_offsets.second {
        return string;
    }
    Factory::new_sub_string_handle(
        Isolate::factory(isolate),
        string,
        whitespace_offsets.first as u32,
        whitespace_offsets.second,
    )
}

impl IntlMathematicalValue {
    /// https://tc39.es/ecma262/#sec-tointlmathematicalvalue
    pub unsafe fn from(isolate: *mut Isolate, value: Handle<Object>) -> Maybe<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let primValue be ? ToPrimitive(value, number).
        let mut prim_value = Handle::<Object>::new();
        if is_js_receiver(value.deref_object()) {
            if !JSReceiver::to_primitive_handle(
                isolate,
                cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(value),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut prim_value)
            {
                return Maybe::<Self>::from_null_maybe_type(NULL_MAYBE);
            }
        } else {
            prim_value = value;
        }
        let mut result = Self::new();
        // 2. If Type(primValue) is BigInt, return the mathematical value of
        // primValue.
        if is_bigint(prim_value.deref_object()) {
            result.value = prim_value;
            result.approx = BigInt::as_int64(
                cast::<Handle<Object>, Handle<BigInt>, BigInt, Object>(prim_value).arrow().arrow(),
                std::ptr::null_mut::<bool>(),
            ) as f64;
            return just::<Self>(result);
        }
        if is_oddball(prim_value.deref_object()) {
            prim_value = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(Oddball::to_number_with_isolate(
                isolate,
                DirectHandle::<Oddball>::from_handle(cast::<Handle<Object>, Handle<Oddball>, Oddball, Object>(
                    prim_value,
                )),
            ));
        }
        if is_number(prim_value.deref_object()) {
            result.value = prim_value;
            result.approx = Object::number_value_object(prim_value.deref_object());
            return just::<Self>(result);
        }
        if !is_string(prim_value.deref_object()) {
            // No need to convert from Number to String, just call ToNumber.
            if !Object::to_number_object_handle(isolate, prim_value).to_object(&raw mut result.value) {
                return Maybe::<Self>::from_null_maybe_type(NULL_MAYBE);
            }
            result.approx = Object::number_value_object(result.value.deref_object());
            return just::<Self>(result);
        }
        let mut string = cast::<Handle<Object>, Handle<String>, String, Object>(prim_value);
        string = trim_white_space_or_line_terminator(isolate, string);
        if String::length(string.arrow().arrow()) == 0 {
            result.value = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::zero(), isolate));
            result.approx = 0.0;
            return just::<Self>(result);
        }
        // We may have a NonDecimalIntegerLiteral:
        if 2 < String::length(string.arrow().arrow()) && String::get(string.arrow().arrow(), 0) == b'0' as u16 {
            let ch = String::get(string.arrow().arrow(), 1);
            if ch == b'b' as u16
                || ch == b'B' as u16
                || ch == b'o' as u16
                || ch == b'O' as u16
                || ch == b'x' as u16
                || ch == b'X' as u16
            {
                result.approx = string_to_double_isolate(
                    isolate,
                    DirectHandle::<String>::from_handle(string),
                    ConversionFlag::ALLOW_NON_DECIMAL_PREFIX,
                    0.0,
                );
                // If approx is within the precision, just return as Number.
                if result.approx < MAX_SAFE_INTEGER {
                    result.value = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_young(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            result.approx,
                        ),
                    );
                    return just::<Self>(result);
                }
                // Otherwise return the BigInt
                let maybe_bigint = string_to_bigint(isolate, DirectHandle::<String>::from_handle(string));
                // If the parsing of BigInt fail, return nan
                if !maybe_bigint.to_handle_2::<Object>(&raw mut result.value) {
                    if Isolate::has_exception(isolate) {
                        return nothing::<Self>();
                    }
                    result.value = Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::nan_value(
                        factory as *mut FactoryBase<Factory>,
                    ));
                }
                return just::<Self>(result);
            }
        }
        // If it does not fit StrDecimalLiteral StrWhiteSpace_opt, string_to_double will
        // parse it as NaN, in that case, return NaN.
        result.approx = string_to_double_isolate(
            isolate,
            DirectHandle::<String>::from_handle(string),
            ConversionFlag::NO_CONVERSION_FLAG,
            0.0,
        );
        if isnan_f64(result.approx) {
            result.value = Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::nan_value(
                factory as *mut FactoryBase<Factory>,
            ));
            return just::<Self>(result);
        }
        // Handle Infinity / +Infinity / -Infinity
        if !isfinite_f64(result.approx) {
            if result.approx < 0.0 {
                result.value = Handle::<Object>::from_handle::<HeapNumber>(
                    FactoryBase::<Factory>::minus_infinity_value::<Isolate>(factory as *mut FactoryBase<Factory>),
                );
            } else {
                result.value =
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::infinity_value::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ));
            }
            return just::<Self>(result);
        }
        // At this point, str is for sure fit
        // "StrNumericLiteral StrWhiteSpace_opt" excluding "(+|-)?Infinity"
        result.value = Handle::<Object>::from_handle::<String>(string);
        just::<Self>(result)
    }

    pub unsafe fn to_formattable(ret: *mut Maybe<Formattable>, this: *const Self, isolate: *mut Isolate) {
        if is_number((*this).value.deref_object()) {
            {
                rt::temp!(t, Formattable);
                construct_from_f64(t.p(), (*this).approx);
                just_move_formattable(ret, t.live());
            }
            return;
        }
        let mut string = DirectHandle::<String>::new();
        if !Self::to_string(this, isolate).to_direct_handle(&raw mut string) {
            Maybe::<Formattable>::construct_from_null_maybe_type_formattable(ret, NULL_MAYBE);
            return;
        }
        if exceeds_max_icu_formatted_digits(string) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<Formattable>::construct_from_null_maybe_type_formattable(ret, NULL_MAYBE);
            return;
        }
        let mut status = U_ZERO_ERROR;
        {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let mut flat = rt::room!(FlatContent);
            String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
            let length = signed_string_length_string_direct_handle(string);
            if FlatContent::is_one_byte(&raw const flat) {
                rt::object!(
                    Formattable,
                    result = construct_with_number(
                        StringPiece::with_offset(
                            FlatContent::to_one_byte_vector(&raw const flat).begin() as *const i8,
                            length
                        ),
                        &raw mut status
                    )
                );
                if u_success(status) != 0 {
                    just_formattable(ret, result);
                    return;
                }
            } else {
                rt::object!(basic_string<i8>, converted = String::to_std_string(string.arrow().arrow().arrow()));
                rt::object!(
                    Formattable,
                    result = construct_with_number(StringPiece::from_string(converted), &raw mut status)
                );
                if u_success(status) != 0 {
                    just_formattable(ret, result);
                    return;
                }
            }
        }
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        Maybe::<Formattable>::construct_from_null_maybe_type_formattable(ret, NULL_MAYBE);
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
pub unsafe fn flatten_regions_to_parts(ret: *mut VectorNumberFormatSpan, regions: *mut VectorNumberFormatSpan) {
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
        __wrap_iter<*mut NumberFormatSpan>,
        Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
        *mut NumberFormatSpan,
        (),
        __unwrap_iter_impl<__wrap_iter<*mut NumberFormatSpan>>,
    >(
        VectorNumberFormatSpan::begin(regions), VectorNumberFormatSpan::end(regions), Some(cmp_number_format_span_plain)
    );
    rt::scoped!(
        VectorElementOfImplCorpusTypeAllocator,
        overlapping_region_index_stack = VectorElementOfImplCorpusTypeAllocator::new()
    );
    // At least one item in regions must be a region spanning the entire string.
    // Due to the sorting above, the first item in the vector will be one of them.
    VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(&raw mut overlapping_region_index_stack, 0);
    let mut top_region = *VectorNumberFormatSpan::at(regions, 0);
    let mut region_iterator: usize = 1;
    let entire_size = top_region.end_pos;
    *ret = VectorNumberFormatSpan::new();
    let _out_parts = rt::guard(ret);
    // The "climber" is a cursor that advances from left to right climbing "up"
    // and "down" the mountains. Whenever the climber moves to the right, that
    // represents an item of output.
    let mut climber: i32 = 0;
    while climber < entire_size {
        let next_region_begin_pos: i32 = if region_iterator < VectorNumberFormatSpan::size(regions) {
            (*VectorNumberFormatSpan::at(regions, region_iterator)).begin_pos
        } else {
            // finish off the rest of the input by proceeding to the end.
            entire_size
        };
        if climber < next_region_begin_pos {
            while top_region.end_pos < next_region_begin_pos {
                if climber < top_region.end_pos {
                    // step down
                    VectorNumberFormatSpan::push_back_move_move(
                        ret,
                        NumberFormatSpan::new(top_region.field_id, climber, top_region.end_pos),
                    );
                    climber = top_region.end_pos;
                } else {
                    // drop down
                }
                VectorElementOfImplCorpusTypeAllocator::pop_back(&raw mut overlapping_region_index_stack);
                top_region = *VectorNumberFormatSpan::at(
                    regions,
                    *VectorElementOfImplCorpusTypeAllocator::back(&raw mut overlapping_region_index_stack),
                );
            }
            if climber < next_region_begin_pos {
                // cross a plateau/mesa/valley
                VectorNumberFormatSpan::push_back_move_move(
                    ret,
                    NumberFormatSpan::new(top_region.field_id, climber, next_region_begin_pos),
                );
                climber = next_region_begin_pos;
            }
        }
        if region_iterator < VectorNumberFormatSpan::size(regions) {
            VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                &raw mut overlapping_region_index_stack,
                region_iterator,
            );
            region_iterator += 1;
            top_region = *VectorNumberFormatSpan::at(
                regions,
                *VectorElementOfImplCorpusTypeAllocator::back(&raw mut overlapping_region_index_stack),
            );
        }
    }
    core::mem::forget(_out_parts);
}

pub unsafe fn construct_parts(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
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
    ((**(formatted as *const *const FormattedValueVtable)).to_string)(formatted_text, formatted, &raw mut status);
    let _formatted_text = rt::guard(formatted_text);
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    let length = UnicodeString::length(formatted_text);
    let mut index = start_index;
    if length == 0 {
        return just::<i32>(index);
    }
    rt::scoped!(VectorNumberFormatSpan, regions = VectorNumberFormatSpan::new());
    // Add a "literal" backdrop for the entire string. This will be used if no
    // other region covers some part of the formatted string. It's possible
    // there's another field with exactly the same begin and end as this backdrop,
    // in which case the backdrop's field_id of -1 will give it lower priority.
    VectorNumberFormatSpan::push_back_move_move(
        &raw mut regions,
        NumberFormatSpan::new(-1, 0, UnicodeString::length(formatted_text)),
    );
    rt::local!(tracker = FormatRangeSourceTracker::construct());
    {
        rt::object!(ConstrainedFieldPosition, cfpos = construct_6());
        while ((**(formatted as *const *const FormattedValueVtable)).next_position)(formatted, cfpos, &raw mut status)
            != 0
        {
            let category = ConstrainedFieldPosition::get_category(cfpos);
            let field = ConstrainedFieldPosition::get_field(cfpos);
            let start = ConstrainedFieldPosition::get_start(cfpos);
            let limit = ConstrainedFieldPosition::get_limit(cfpos);
            if category == UFIELD_CATEGORY_NUMBER_RANGE_SPAN as i32 {
                FormatRangeSourceTracker::add(tracker, field, start, limit);
            } else {
                VectorNumberFormatSpan::push_back_move_move(
                    &raw mut regions,
                    NumberFormatSpan::new(field, start, limit),
                );
            }
        }
    }
    rt::object!(VectorNumberFormatSpan, parts = flatten_regions_to_parts(&raw mut regions));
    let mut it = VectorNumberFormatSpan::begin(parts);
    while lt_strong_ordering_2(
        cmp_ptr::<NumberFormatSpan>(it, VectorNumberFormatSpan::end(parts)),
        CmpUnspecifiedParam { _empty: 0 },
    ) {
        let part = *it.deref();
        let mut field_type_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::literal_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        if part.field_id != -1 {
            if style_is_unit && part.field_id == UNUM_PERCENT_FIELD as i32 {
                // Special case when style is unit.
                field_type_string = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::unit_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                );
            } else {
                field_type_string = Intl::number_field_to_type(isolate, &raw const part, formatted_text, is_nan);
            }
        }
        let mut substring = DirectHandle::<String>::new();
        if !Intl::to_string_with_begin(isolate, formatted_text, part.begin_pos, part.end_pos).to(&raw mut substring) {
            return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
        }
        if output_source {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                field_type_string,
                substring,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::source_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                Intl::source_string(
                    isolate,
                    FormatRangeSourceTracker::get_source(tracker, part.begin_pos, part.end_pos),
                ),
            );
        } else if output_unit {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                field_type_string,
                substring,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                unit,
            );
        } else {
            Intl::add_element(isolate, result, index as u32, field_type_string, substring);
        }
        index = index.wrapping_add(1);
        __wrap_iter::<*mut NumberFormatSpan>::post_inc(&raw mut it, 0);
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(result.deref()));
    just::<i32>(index)
}

impl Intl {
    /// A helper function to implement formatToParts which add element to array
    pub unsafe fn add_number_elements(
        isolate: *mut Isolate,
        formatted: *const FormattedValue,
        result: DirectHandle<JSArray>,
        start_index: i32,
        unit: DirectHandle<String>,
    ) -> Maybe<i32> {
        construct_parts(isolate, formatted, result, start_index, true, false, false, true, unit)
    }
}

/// https://tc39.es/ecma262/#sec-partitionnumberrangepattern
pub unsafe fn partition_number_range_pattern_js_array(
    isolate: *mut Isolate,
    number_format: DirectHandle<JSNumberFormat>,
    start: Handle<Object>,
    end: Handle<Object>,
    func_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    // 4. Let x be ? ToIntlMathematicalValue(start).
    let mut x = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::to_ptr_2(&IntlMathematicalValue::from(isolate, start), &raw mut x) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let y be ? ToIntlMathematicalValue(end).
    let mut y = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::to_ptr_2(&IntlMathematicalValue::from(isolate, end), &raw mut y) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 1. If x is not-a-number or y is not-a-number, throw a RangeError exception.
    if IntlMathematicalValue::is_nan(&raw const x) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"start\0"), AllocationType::Young),
                    start,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if IntlMathematicalValue::is_nan(&raw const y) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"end\0"), AllocationType::Young),
                    end,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        ManagedPtr<LocalizedNumberFormatter>,
        icu_number_formatter = Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
            JSNumberFormat::icu_number_formatter(number_format.arrow().arrow().arrow()).arrow()
        )
    );
    rt::object!(
        Maybe<LocalizedNumberRangeFormatter>,
        maybe_range_formatter = JSNumberFormat::get_range_formatter(
            isolate,
            JSNumberFormat::locale(number_format.arrow().arrow().arrow()),
            ManagedPtr::<LocalizedNumberFormatter>::deref(&raw mut icu_number_formatter)
        )
    );
    if Maybe::<LocalizedNumberRangeFormatter>::is_empty_2(maybe_range_formatter) {
        return MaybeDirectHandle::<JSArray>::new();
    }
    rt::object!(
        LocalizedNumberRangeFormatter,
        nrfmt =
            Maybe::<LocalizedNumberRangeFormatter>::from_just_localized_number_range_formatter(maybe_range_formatter)
    );
    rt::object!(
        Maybe<FormattedNumberRange>,
        maybe_formatted = IntlMathematicalValue::format_range(isolate, nrfmt, &raw const x, &raw const y)
    );
    if Maybe::<FormattedNumberRange>::is_empty_2(maybe_formatted) {
        return MaybeDirectHandle::<JSArray>::from_direct_handle(DirectHandle::<JSArray>::new());
    }
    let mut formatted = rt::room!(FormattedNumberRange);
    Maybe::<FormattedNumberRange>::from_just_mut_formatted_number_range(&raw mut formatted, maybe_formatted);
    let _formatted = rt::guard(&raw mut formatted);
    // is_nan
    format_range_to_js_array(
        isolate,
        &raw const formatted.base,
        ManagedPtr::<LocalizedNumberFormatter>::raw(&raw mut icu_number_formatter),
        false,
    )
}

pub unsafe fn partition_number_range_pattern_string(
    isolate: *mut Isolate,
    number_format: DirectHandle<JSNumberFormat>,
    start: Handle<Object>,
    end: Handle<Object>,
    func_name: *const i8,
) -> MaybeDirectHandle<String> {
    let factory = Isolate::factory(isolate);
    // 4. Let x be ? ToIntlMathematicalValue(start).
    let mut x = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::to_ptr_2(&IntlMathematicalValue::from(isolate, start), &raw mut x) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let y be ? ToIntlMathematicalValue(end).
    let mut y = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::to_ptr_2(&IntlMathematicalValue::from(isolate, end), &raw mut y) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 1. If x is not-a-number or y is not-a-number, throw a RangeError exception.
    if IntlMathematicalValue::is_nan(&raw const x) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<6>(factory, rt::literal(b"start\0"), AllocationType::Young),
                    start,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if IntlMathematicalValue::is_nan(&raw const y) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"end\0"), AllocationType::Young),
                    end,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        ManagedPtr<LocalizedNumberFormatter>,
        icu_number_formatter = Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
            JSNumberFormat::icu_number_formatter(number_format.arrow().arrow().arrow()).arrow()
        )
    );
    rt::object!(
        Maybe<LocalizedNumberRangeFormatter>,
        maybe_range_formatter = JSNumberFormat::get_range_formatter(
            isolate,
            JSNumberFormat::locale(number_format.arrow().arrow().arrow()),
            ManagedPtr::<LocalizedNumberFormatter>::deref(&raw mut icu_number_formatter)
        )
    );
    if Maybe::<LocalizedNumberRangeFormatter>::is_empty_2(maybe_range_formatter) {
        return MaybeDirectHandle::<String>::new();
    }
    rt::object!(
        LocalizedNumberRangeFormatter,
        nrfmt =
            Maybe::<LocalizedNumberRangeFormatter>::from_just_localized_number_range_formatter(maybe_range_formatter)
    );
    rt::object!(
        Maybe<FormattedNumberRange>,
        maybe_formatted = IntlMathematicalValue::format_range(isolate, nrfmt, &raw const x, &raw const y)
    );
    if Maybe::<FormattedNumberRange>::is_empty_2(maybe_formatted) {
        return MaybeDirectHandle::<String>::from_direct_handle(DirectHandle::<String>::new());
    }
    let mut formatted = rt::room!(FormattedNumberRange);
    Maybe::<FormattedNumberRange>::from_just_mut_formatted_number_range(&raw mut formatted, maybe_formatted);
    let _formatted = rt::guard(&raw mut formatted);
    // is_nan
    format_to_string_with_localized_number_formatter(
        isolate,
        &raw const formatted.base,
        ManagedPtr::<LocalizedNumberFormatter>::raw(&raw mut icu_number_formatter),
        false,
    )
}

pub unsafe fn format_to_string(isolate: *mut Isolate, formatted: *const FormattedValue) -> MaybeDirectHandle<String> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValueVtable)).to_string)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
}

pub unsafe fn format_to_string_with_localized_number_formatter(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    p3: *const LocalizedNumberFormatter,
    p4: bool,
) -> MaybeDirectHandle<String> {
    format_to_string(isolate, formatted)
}

pub unsafe fn format_to_js_array(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    lfmt: *const LocalizedNumberFormatter,
    is_nan: bool,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    let is_unit: bool = {
        rt::temp!(t, UnicodeString);
        to_skeleton(t.p(), lfmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, &raw mut status);
        matches!(style_from_skeleton(t.live()), Style::UNIT)
    };
    check_4!(u_success(status), c"U_SUCCESS(status)");
    let factory = Isolate::factory(isolate);
    let result = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let mut format_to_parts: i32 = 0;
    if !Maybe::<i32>::to(
        &construct_parts(
            isolate,
            formatted,
            result,
            0,
            is_unit,
            is_nan,
            output_source,
            false,
            DirectHandle::<String>::new(),
        ),
        &raw mut format_to_parts,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_direct_handle(result)
}

pub unsafe fn format_range_to_js_array(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    lfmt: *const LocalizedNumberFormatter,
    is_nan: bool,
) -> MaybeDirectHandle<JSArray> {
    format_to_js_array(isolate, formatted, lfmt, is_nan, true)
}

impl JSNumberFormat {
    pub unsafe fn get_range_formatter(
        ret: *mut Maybe<LocalizedNumberRangeFormatter>,
        isolate: *mut Isolate,
        locale: Tagged<String>,
        number_formatter: *const LocalizedNumberFormatter,
    ) {
        let mut status = U_ZERO_ERROR;
        rt::local!(perror, UParseError);
        rt::object!(basic_string<i8>, locale_str = String::to_std_string(locale.arrow()));
        rt::local!(range_formatter, LocalizedNumberRangeFormatter);
        {
            rt::temp!(t, UnlocalizedNumberRangeFormatter);
            rt::temp!(t_2, UnicodeString);
            rt::temp!(t_3, UnlocalizedNumberFormatter);
            rt::temp!(t_4, UnlocalizedNumberRangeFormatter);
            rt::temp!(t_5, Locale);
            number_formatter_both(
                t_4.p(),
                {
                    *t.p() = rt::zeroed!(UnlocalizedNumberRangeFormatter);
                    UnlocalizedNumberRangeFormatter::construct(t.p());
                    t.live()
                } as *mut NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>,
                {
                    for_skeleton(
                        t_3.p(),
                        {
                            to_skeleton(
                                t_2.p(),
                                number_formatter as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                                &raw mut status,
                            );
                            t_2.live()
                        },
                        perror,
                        &raw mut status,
                    );
                    t_3.live()
                },
            );
            locale_mut_2(range_formatter, t_4.live(), {
                for_language_tag(t_5.p(), StringPiece::from_string(locale_str), &raw mut status);
                t_5.live()
            });
        }
        let _range_formatter = rt::guard(range_formatter);
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<LocalizedNumberRangeFormatter>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        just_localized_number_range_formatter(ret, range_formatter);
    }

    pub unsafe fn format_numeric(
        isolate: *mut Isolate,
        lfmt: *const LocalizedNumberFormatter,
        numeric_obj: Handle<Object>,
    ) -> MaybeDirectHandle<String> {
        rt::object!(Maybe<FormattedNumber>, maybe_format = icu_format_number(isolate, lfmt, numeric_obj));
        if Maybe::<FormattedNumber>::is_empty_2(maybe_format) {
            return MaybeDirectHandle::<String>::from_direct_handle(DirectHandle::<String>::new());
        }
        let mut formatted = rt::room!(FormattedNumber);
        Maybe::<FormattedNumber>::from_just_mut_formatted_number(&raw mut formatted, maybe_format);
        let _formatted = rt::guard(&raw mut formatted);
        format_to_string(isolate, &raw const formatted.base)
    }

    /// https://tc39.es/ecma262/#sec-number-format-functions
    pub unsafe fn number_format_function(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        value: Handle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 4. Let x be ? ToIntlMathematicalValue(value).
        let mut x = IntlMathematicalValue::new();
        if !Maybe::<IntlMathematicalValue>::to_ptr_2(&IntlMathematicalValue::from(isolate, value), &raw mut x) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Return FormatNumeric(nf, x).
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            lfmt = Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                Self::icu_number_formatter(number_format.arrow().arrow().arrow()).arrow()
            )
        );
        rt::object!(
            Maybe<FormattedNumber>,
            maybe_formatted = IntlMathematicalValue::format_numeric(
                isolate,
                ManagedPtr::<LocalizedNumberFormatter>::raw(&raw mut lfmt),
                &raw const x
            )
        );
        if Maybe::<FormattedNumber>::is_empty_2(maybe_formatted) {
            return MaybeDirectHandle::<String>::from_direct_handle(DirectHandle::<String>::new());
        }
        let mut formatted = rt::room!(FormattedNumber);
        Maybe::<FormattedNumber>::from_just_mut_formatted_number(&raw mut formatted, maybe_formatted);
        let _formatted = rt::guard(&raw mut formatted);
        format_to_string(isolate, &raw const formatted.base)
    }

    pub unsafe fn format_to_parts(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        numeric_obj: Handle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let mut value = IntlMathematicalValue::new();
        if !Maybe::<IntlMathematicalValue>::to_ptr_2(&IntlMathematicalValue::from(isolate, numeric_obj), &raw mut value)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            lfmt = Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                Self::icu_number_formatter(number_format.arrow().arrow().arrow()).arrow()
            )
        );
        rt::object!(
            Maybe<FormattedNumber>,
            maybe_formatted = IntlMathematicalValue::format_numeric(
                isolate,
                ManagedPtr::<LocalizedNumberFormatter>::raw(&raw mut lfmt),
                &raw const value
            )
        );
        if Maybe::<FormattedNumber>::is_empty_2(maybe_formatted) {
            return MaybeDirectHandle::<JSArray>::from_direct_handle(DirectHandle::<JSArray>::new());
        }
        let mut formatted = rt::room!(FormattedNumber);
        Maybe::<FormattedNumber>::from_just_mut_formatted_number(&raw mut formatted, maybe_formatted);
        let _formatted = rt::guard(&raw mut formatted);
        format_to_js_array(
            isolate,
            &raw const formatted.base,
            ManagedPtr::<LocalizedNumberFormatter>::raw(&raw mut lfmt),
            IntlMathematicalValue::is_nan(&raw const value),
            false,
        )
    }

    // https://tc39.es/ecma262/#sec-number-format-functions

    /// https://tc39.es/ecma402/#sec-formatnumericrange
    pub unsafe fn format_numeric_range(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        x_obj: Handle<Object>,
        y_obj: Handle<Object>,
    ) -> MaybeDirectHandle<String> {
        partition_number_range_pattern_string(
            isolate,
            number_format,
            x_obj,
            y_obj,
            c"Intl.NumberFormat.prototype.formatRange".as_ptr(),
        )
    }

    /// https://tc39.es/ecma402/#sec-formatnumericrangetoparts
    pub unsafe fn format_numeric_range_to_parts(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        x_obj: Handle<Object>,
        y_obj: Handle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        partition_number_range_pattern_js_array(
            isolate,
            number_format,
            x_obj,
            y_obj,
            c"Intl.NumberFormat.prototype.formatRangeToParts".as_ptr(),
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
    pub unsafe fn key() -> *const i8 { c"NumberElements".as_ptr() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

impl Key for CheckNumberElements {
    #[inline(always)]
    unsafe fn key() -> *const i8 { CheckNumberElements::key() }
}

impl Path for CheckNumberElements {
    #[inline(always)]
    unsafe fn path() -> *const i8 { CheckNumberElements::path() }
}

impl JSNumberFormat {
    pub unsafe fn get_available_locales() -> *const SetStringString {
        AvailableLocales::<CheckNumberElements>::get(LazyInstanceImplCheckNumberElements::pointer::<24>(
            AVAILABLE_LOCALES.p(),
        ))
    }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckNumberElements> = rt::Global::zeroed();
