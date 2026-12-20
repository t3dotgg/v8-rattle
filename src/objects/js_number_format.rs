// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-number-format-inl.h, src/objects/js-number-format.cc, src/objects/js-number-format.h

use crate::imports::{
    compactLong, compactShort, createInstanceByName, ctor_ConstChar16Ptr, ctor_MeasureUnit_ref, ctor_StringPiece,
    engineering, forLanguageTag, forSkeleton, formatDecimal, formatDouble, formatFormattableRange, getAvailable,
    getPercent, getSubtype, getType, icu_78_ctor_Locale_ref_4c688, icu_78_ctor_b53b6, icu_78_ctor_c9fb0,
    icu_78_ctor_d25a7, icu_78_ctor_f64, icu_78_ctor_i8_ptr_0e3bd, icu_78_ctor_i8_ptr_e511e,
    icu_78_op_assign_MeasureUnit_ref_2ac2e, icu_78_op_assign_MeasureUnit_ref_d0cda,
    icu_78_op_assign_UnicodeString_ref_c40d1, incrementExact, locale_const, minMaxFraction, minMaxSignificantDigits,
    numberFormatterBoth, number_adoptSymbols_NumberingSystem_ptr_const_89a44,
    number_grouping_UNumberGroupingStrategy_const_fc6bf, number_integerWidth_IntegerWidth_ref_const_d7a4d,
    number_locale_Locale_ref_7b543, number_precision_Precision_ref_const_fe53b,
    number_roundingMode_UNumberFormatRoundingMode_daca7, number_sign_UNumberSignDisplay_const_462db,
    number_unit_MeasureUnit_ref_const_380e8, op_assign_FormattedNumber_ref, op_assign_UnlocalizedNumberFormatter_ref,
    op_eq_UObject_ref, perUnit, powerOfTen, roundingMode_const, scale, scientific, setUnicodeKeywordValue, simple,
    strcmp, tempSubString, toSkeleton, trailingZeroDisplay, ucurr_getDefaultFractionDigits_78, unitWidth_const,
    unlimited, withMinFraction, withSignificantDigits, zeroFillTo,
};
use crate::include::v8_internal::kIcuLocalizedNumberFormatterTag;
use crate::include::v8_maybe::{
    Just_Formattable, Just_Formattable_148, Just_FormattedNumber, Just_FormattedNumberRange,
    Just_LocalizedNumberRangeFormatter, Just_pair_MeasureUnit_MeasureUnit, Maybe, Maybe_pair_MeasureUnit_MeasureUnit,
    Nothing_IntlMathematicalValue, Nothing_pair_MeasureUnit_MeasureUnit, kNullMaybe, v8_Just_T_140_d378b,
    v8_Just_T_148_b0ff5,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::__Cr_sort_T_T_fn_946_1f387;
use crate::lib::__algorithm::transform::transform;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::{__Cr_op_cmp_T_T_200_76589, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_3d01, __tree_iterator_af2b};
use crate::lib::__utility::pair::{
    __Cr_make_pair_T_T_525_9be21, pair, pair_const_string_MeasureUnit, pair_const_string_const_string,
};
use crate::lib::__vector::vector::{
    vector_ElementOfImplCorpusType, vector_MeasureUnit, vector_NumberFormatSpan, vector_string,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::ctype::toupper;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_const_string_MeasureUnit_less, map_string_string};
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::{
    basic_string, op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::char16ptr::ConstChar16Ptr;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::parseerr::UParseError;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_FAILURE, U_ILLEGAL_ARGUMENT_ERROR, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::currunit::CurrencyUnit;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValue_vtable,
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
use crate::opaque::{__value_type_const_string_MeasureUnit, __value_type_const_string_const_string};
use crate::src::base::bounds::IsInRange_i32_i8;
use crate::src::base::lazy_instance::{LazyInstanceImpl_0828, LazyInstanceImpl_UnitFactory_8ed1};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    ShouldThrow, allocation_type, kDontThrow, kMaxSafeInteger, kThrowOnError, new_js_object_type, to_primitive_hint,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_4656;
use crate::src::copies::lib::array::{
    to_array_const_string_view_2, to_array_const_string_view_3, to_array_const_string_view_4,
    to_array_const_string_view_5,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Smi};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::numbers::conversions::{
    ALLOW_NON_DECIMAL_PREFIX, NO_CONVERSION_FLAG, StringToBigInt, StringToDouble_Isolate_ptr,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    IsBigInt, IsJSNumberFormat, IsJSNumberFormat_Tagged_HeapObject, IsJSReceiver, IsOddball, IsString,
};
use crate::src::objects::intl_objects::{
    Intl, Intl_AvailableLocales, Intl_CompactDisplay, Intl_FormatRangeSourceTracker, Intl_Notation,
    Intl_NumberFormatDigitOptions, Intl_ResolvedLocale, Intl_RoundingMode, NumberFormatSpan, intl_compact_display,
    intl_notation, intl_rounding_mode, intl_rounding_type, intl_trailing_zero_display,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsNaN, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{False, Oddball, Undefined};
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetStringOption, GetStringOption_span_const_string_view,
    GetStringOrBooleanOption_UseGrouping,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_JSFunction_Undefined, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMember_Union_JSFunction_Undefined};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::strings::char_predicates::{AsciiAlphaToLower, IsDecimalDigit, IsWhiteSpaceOrLineTerminator};

impl JSNumberFormat {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).locale_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).locale_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn icu_number_formatter(this: *const Self) -> internal_Tagged_c3d49<Managed<LocalizedNumberFormatter>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<LocalizedNumberFormatter>>(
            (*this).icu_number_formatter_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_number_formatter(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<LocalizedNumberFormatter>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_number_formatter_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<LocalizedNumberFormatter>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_format(this: *const Self) -> Tagged_Union_JSFunction_Undefined {
        (*this).bound_format_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_format(this: *mut Self, value: Tagged_Union_JSFunction_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSFunction_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_format_,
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
pub type Style = i32;
pub mod style {
    pub const DECIMAL: i32 = 0;
    pub const PERCENT: i32 = 1;
    pub const CURRENCY: i32 = 2;
    pub const UNIT: i32 = 3;
}

/// [[CurrencyDisplay]] is one of the values "code", "symbol", "name",
/// or "narrowSymbol" identifying the display of the currency number format.
pub type CurrencyDisplay = i32;
pub mod currency_display {
    pub const CODE: i32 = 0;
    pub const SYMBOL: i32 = 1;
    pub const NAME: i32 = 2;
    pub const NARROW_SYMBOL: i32 = 3;
}

/// [[CurrencySign]] is one of the String values "standard" or "accounting",
/// specifying whether to render negative numbers in accounting format, often
/// signified by parenthesis. It is only used when [[Style]] has the value
/// "currency" and when [[SignDisplay]] is not "never".
pub type CurrencySign = i32;
pub mod currency_sign {
    pub const STANDARD: i32 = 0;
    pub const ACCOUNTING: i32 = 1;
}

/// [[UnitDisplay]] is one of the String values "short", "narrow", or "long",
/// specifying whether to display the unit as a symbol, narrow symbol, or
/// localized long name if formatting with the "unit" style. It is
/// only used when [[Style]] has the value "unit".
pub type UnitDisplay = i32;
pub mod unit_display {
    pub const SHORT: i32 = 0;
    pub const NARROW: i32 = 1;
    pub const LONG: i32 = 2;
}

/// [[SignDisplay]] is one of the String values "auto", "always", "never", or
/// "exceptZero", specifying whether to show the sign on negative numbers
/// only, positive and negative numbers including zero, neither positive nor
/// negative numbers, or positive and negative numbers but not zero.
pub type SignDisplay = i32;
pub mod sign_display {
    pub const AUTO: i32 = 0;
    pub const ALWAYS: i32 = 1;
    pub const NEVER: i32 = 2;
    pub const EXCEPT_ZERO: i32 = 3;
    pub const NEGATIVE: i32 = 4;
}

/// [[UseGrouping]] is ....
pub type UseGrouping = i32;
pub mod use_grouping {
    pub const OFF: i32 = 0;
    pub const MIN2: i32 = 1;
    pub const AUTO: i32 = 2;
    pub const ALWAYS: i32 = 3;
}

pub unsafe fn ToUNumberUnitWidth_CurrencyDisplay(currency_display: CurrencyDisplay) -> UNumberUnitWidth {
    match currency_display {
        currency_display::SYMBOL => return UNUM_UNIT_WIDTH_SHORT,
        currency_display::CODE => return UNUM_UNIT_WIDTH_ISO_CODE,
        currency_display::NAME => return UNUM_UNIT_WIDTH_FULL_NAME,
        currency_display::NARROW_SYMBOL => return UNUM_UNIT_WIDTH_NARROW,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToUNumberUnitWidth(unit_display: UnitDisplay) -> UNumberUnitWidth {
    match unit_display {
        unit_display::SHORT => return UNUM_UNIT_WIDTH_SHORT,
        unit_display::LONG => return UNUM_UNIT_WIDTH_FULL_NAME,
        unit_display::NARROW => return UNUM_UNIT_WIDTH_NARROW,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToUNumberSignDisplay(sign_display: SignDisplay, currency_sign: CurrencySign) -> UNumberSignDisplay {
    match sign_display {
        sign_display::AUTO => {
            if currency_sign == currency_sign::ACCOUNTING {
                return UNUM_SIGN_ACCOUNTING;
            }
            return UNUM_SIGN_AUTO;
        }
        sign_display::NEVER => return UNUM_SIGN_NEVER,
        sign_display::ALWAYS => {
            if currency_sign == currency_sign::ACCOUNTING {
                return UNUM_SIGN_ACCOUNTING_ALWAYS;
            }
            return UNUM_SIGN_ALWAYS;
        }
        sign_display::EXCEPT_ZERO => {
            if currency_sign == currency_sign::ACCOUNTING {
                return UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO;
            }
            return UNUM_SIGN_EXCEPT_ZERO;
        }
        sign_display::NEGATIVE => {
            if currency_sign == currency_sign::ACCOUNTING {
                return UNUM_SIGN_ACCOUNTING_NEGATIVE;
            }
            return UNUM_SIGN_NEGATIVE;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Intl {
    pub unsafe fn ToICUNotation(notation: Intl_Notation, compact_display: Intl_CompactDisplay) -> Notation {
        match notation {
            intl_notation::STANDARD => return simple(),
            intl_notation::SCIENTIFIC => return scientific().base,
            intl_notation::ENGINEERING => return engineering().base,
            // 29. If notation is "compact", then
            intl_notation::COMPACT => {
                // 29. a. Set numberFormat.[[CompactDisplay]] to compactDisplay.
                if compact_display == intl_compact_display::SHORT {
                    return compactShort();
                }
                return compactLong();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn ToUNumberFormatRoundingMode(rounding_mode: Intl_RoundingMode) -> UNumberFormatRoundingMode {
    match rounding_mode {
        intl_rounding_mode::kCeil => return UNUM_ROUND_CEILING,
        intl_rounding_mode::kFloor => return UNUM_ROUND_FLOOR,
        intl_rounding_mode::kExpand => return UNUM_ROUND_UP,
        intl_rounding_mode::kTrunc => return UNUM_ROUND_DOWN,
        intl_rounding_mode::kHalfCeil => return UNUM_ROUND_HALF_CEILING,
        intl_rounding_mode::kHalfFloor => return UNUM_ROUND_HALF_FLOOR,
        intl_rounding_mode::kHalfExpand => return UNUM_ROUND_HALFUP,
        intl_rounding_mode::kHalfTrunc => return UNUM_ROUND_HALFDOWN,
        intl_rounding_mode::kHalfEven => return UNUM_ROUND_HALFEVEN,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToUNumberGroupingStrategy(use_grouping: UseGrouping) -> UNumberGroupingStrategy {
    match use_grouping {
        use_grouping::OFF => return UNUM_GROUPING_OFF,
        use_grouping::MIN2 => return UNUM_GROUPING_MIN2,
        use_grouping::AUTO => return UNUM_GROUPING_AUTO,
        use_grouping::ALWAYS => return UNUM_GROUPING_ON_ALIGNED,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CreateUnitMap(ret: *mut map_const_string_MeasureUnit_less) {
    let mut status = U_ZERO_ERROR;
    let mut total = getAvailable(std::ptr::null_mut::<MeasureUnit>(), 0, &raw mut status);
    status = U_ZERO_ERROR;
    rt::local!(units, vector_MeasureUnit);
    vector_MeasureUnit::__Cr_ctor_usize_50735(units, total as usize);
    let _units = rt::guard(units);
    total = getAvailable(vector_MeasureUnit::data(units), total, &raw mut status);
    map_const_string_MeasureUnit_less::ctor(ret);
    let _map = rt::guard(ret);
    rt::local!(sanctioned, set_string);
    Intl::SanctionedSimpleUnits(sanctioned);
    let _sanctioned = rt::guard(sanctioned);
    let mut it = vector_MeasureUnit::begin(units);
    while !__Cr_op_eq_T_T_bc68b::<MeasureUnit>(it, vector_MeasureUnit::end(units)) {
        // Need to skip none/percent
        if {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), getSubtype(it.op_arrow()), rt::zeroed!(allocator<i8>));
            set_string::count_string_ref(sanctioned, t_1.live()) > 0
                && strcmp(c"none".as_ptr(), getType(it.op_arrow())) != 0
        } {
            {
                rt::temp!(t_3, basic_string<i8>);
                let a_2 = it.op_deref() as *const MeasureUnit;
                <basic_string<i8>>::ctor_0(t_3.p(), getSubtype(it.op_arrow()), rt::zeroed!(allocator<i8>));
                icu_78_op_assign_MeasureUnit_ref_2ac2e(
                    map_const_string_MeasureUnit_less::__Cr_op_index_string_ref_cf1cf(ret, t_3.live()),
                    a_2,
                );
            }
        }
        __wrap_iter::<*mut MeasureUnit>::__Cr_op_inc_0be8d(&raw mut it);
    }
    core::mem::forget(_map);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitFactory_vtable {
    pub destroy: unsafe fn(*mut UnitFactory),
    pub delete: unsafe fn(*mut UnitFactory),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitFactory {
    pub vptr: *const rt::Table,
    /// std::less<> is a transparent comparator and allows for
    /// comparing against std::string_views
    pub map_: map_const_string_MeasureUnit_less,
}

pub static UnitFactory_VTABLE: rt::Const<(rt::VTable<UnitFactory_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnitFactory_vtable {
        destroy: UnitFactory::dtor,
        delete: |p0| unsafe {
            UnitFactory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl UnitFactory {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const UnitFactory_VTABLE.0.0.slots as *const rt::Table;
        CreateUnitMap(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UnitFactory_VTABLE.0.0.slots as *const rt::Table;
        map_const_string_MeasureUnit_less::__Cr_dtor_d9f65(&raw mut (*this).map_);
    }

    /// https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    #[inline]
    pub unsafe fn create(
        ret: *mut MeasureUnit,
        this: *mut Self,
        unitIdentifier: basic_string_view<i8, char_traits_i8>,
    ) {
        // 1. If unitIdentifier is in the following list, return true.
        let found = map_const_string_MeasureUnit_less::find_string_view_ref_1398(
            &raw mut (*this).map_,
            &raw const unitIdentifier,
        );
        if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            MeasureUnit,
            __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
        >(
            found,
            map_const_string_MeasureUnit_less::end::<
                __Cr___tree_node_c55ed<__value_type_const_string_MeasureUnit, pair_const_string_MeasureUnit>,
            >(&raw mut (*this).map_),
        ) {
            ctor_MeasureUnit_ref(
                ret,
                &raw const (*__map_iterator::<__tree_iterator_3d01>::__Cr_op_arrow_const_f7497(&raw const found))
                    .second,
            );
            return;
        }
        // 2. Return false.
        icu_78_ctor_b53b6(ret);
    }
}

/// https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
pub unsafe fn IsSanctionedUnitIdentifier(ret: *mut MeasureUnit, unit: basic_string_view<i8, char_traits_i8>) {
    UnitFactory::create(
        ret,
        LazyInstanceImpl_UnitFactory_8ed1::base_Pointer_61faa(IsSanctionedUnitIdentifier_factory.p()),
        unit,
    );
}

pub static IsSanctionedUnitIdentifier_factory: rt::Global<LazyInstanceImpl_UnitFactory_8ed1> = rt::Global::zeroed();

/// https://tc39.es/ecma402/#sec-iswellformedunitidentifier
pub unsafe fn IsWellFormedUnitIdentifier(
    ret: *mut Maybe_pair_MeasureUnit_MeasureUnit,
    isolate: *mut Isolate,
    unit: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(result, MeasureUnit);
    IsSanctionedUnitIdentifier(result, unit);
    let _result = rt::guard(result);
    rt::local!(none, MeasureUnit);
    icu_78_ctor_b53b6(none);
    let _none = rt::guard(none);
    // 1. If the result of IsSanctionedUnitIdentifier(unitIdentifier) is true,
    // then
    if MeasureUnit::op_ne(result, none as *const UObject) {
        // a. Return true.
        rt::local!(pair, pair<MeasureUnit, MeasureUnit>);
        pair::<MeasureUnit, MeasureUnit>::ctor_MeasureUnit_ref_f2e7(pair, result, none);
        let _pair = rt::guard(pair);
        Just_pair_MeasureUnit_MeasureUnit(ret, pair);
        return;
    }
    // 2. If the substring "-per-" does not occur exactly once in unitIdentifier,
    // then
    let first_per = unit.__Cr_find_i8_ptr_usize_const_47807(c"-per-".as_ptr(), 0);
    if first_per == usize::MAX
        || unit.__Cr_find_i8_ptr_usize_const_47807(c"-per-".as_ptr(), first_per.wrapping_add(5)) != usize::MAX
    {
        // a. Return false.
        Nothing_pair_MeasureUnit_MeasureUnit(ret);
        return;
    }
    // 3. Let numerator be the substring of unitIdentifier from the beginning to
    // just before "-per-".
    let numerator = unit.__Cr_substr_usize_usize_const_620df(0, first_per);
    // 4. If the result of IsSanctionedUnitIdentifier(numerator) is false, then
    {
        rt::temp!(t_1, MeasureUnit);
        IsSanctionedUnitIdentifier(t_1.p(), numerator);
        icu_78_op_assign_MeasureUnit_ref_d0cda(result, t_1.live());
    }
    if op_eq_UObject_ref(result, none as *const UObject) {
        // a. Return false.
        Nothing_pair_MeasureUnit_MeasureUnit(ret);
        return;
    }
    // 5. Let denominator be the substring of unitIdentifier from just after
    // "-per-" to the end.
    let denominator = unit.__Cr_substr_usize_usize_const_620df(first_per.wrapping_add(5), usize::MAX);
    // 6. If the result of IsSanctionedUnitIdentifier(denominator) is false, then
    rt::local!(den_result, MeasureUnit);
    IsSanctionedUnitIdentifier(den_result, denominator);
    let _den_result = rt::guard(den_result);
    if op_eq_UObject_ref(den_result, none as *const UObject) {
        // a. Return false.
        Nothing_pair_MeasureUnit_MeasureUnit(ret);
        return;
    }
    // 7. Return true.
    rt::local!(pair, pair<MeasureUnit, MeasureUnit>);
    pair::<MeasureUnit, MeasureUnit>::ctor_MeasureUnit_ref_f2e7(pair, result, den_result);
    let _pair_2 = rt::guard(pair);
    Just_pair_MeasureUnit_MeasureUnit(ret, pair);
}

/// ecma-402/#sec-currencydigits
/// The currency is expected to an all upper case string value.
pub unsafe fn CurrencyDigits(currency: *const UnicodeString) -> i32 {
    let mut status = U_ZERO_ERROR;
    let fraction_digits = ucurr_getDefaultFractionDigits_78(UnicodeString::getBuffer(currency), &raw mut status) as u32;
    // For missing currency codes, default to the most common, 2
    (if U_SUCCESS(status) != 0 { fraction_digits } else { 2u32 }) as i32
}

pub unsafe fn IsAToZ(ch: i8) -> bool { IsInRange_i32_i8(AsciiAlphaToLower(ch as u32), b'a' as i8, b'z' as i8) }

/// https://tc39.es/ecma402/#sec-iswellformedcurrencycode
pub unsafe fn IsWellFormedCurrencyCode(currency: *const basic_string<i8>) -> bool {
    // Verifies that the input is a well-formed ISO 4217 currency code.
    // https://tc39.es/ecma402/#sec-currency-codes
    // 2. If the number of elements in normalized is not 3, return false.
    if <basic_string<i8>>::__Cr_length_const_f9999(currency) != 3 {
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
    IsAToZ(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(currency, 0))
        && IsAToZ(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(currency, 1))
        && IsAToZ(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(currency, 2))
}

/// Return the style as a String.
pub unsafe fn StyleAsString(isolate: *mut Isolate, style: Style) -> DirectHandle<String_> {
    match style {
        style::PERCENT => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_percent_string_60eea(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        style::CURRENCY => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_currency_string_438f5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        style::UNIT => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_unit_string_039e9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        style::DECIMAL => {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_decimal_string_727dd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Parse the 'currencyDisplay' from the skeleton.
pub unsafe fn CurrencyDisplayString(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String_> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-iso-code"
    if {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), c"unit-width-iso-code".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_code_string_03576(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-full-name;"
    if {
        rt::temp!(t_2, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_2.p(), c"unit-width-full-name".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_name_string_1aaa9(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up unit-width-narrow;
    if {
        rt::temp!(t_3, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_3.p(), c"unit-width-narrow".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_3.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_narrowSymbol_string_b3d3c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // Ex: skeleton as "currency/TWD .00 rounding-mode-half-up"
    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_symbol_string_f9de5(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    )
}

pub unsafe fn UseGroupingFromSkeleton(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<Object> {
    let factory = Isolate::factory(isolate);
    let start: i32 = {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), *UseGroupingFromSkeleton_group.p());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
    };
    if start >= 0 {
        rt::local!(check, UnicodeString);
        tempSubString(check, skeleton, start.wrapping_add(6), i32::MAX);
        let _check = rt::guard(check);
        // Ex: skeleton as
        // .### rounding-mode-half-up group-off
        if {
            rt::temp!(t_2, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_2.p(), c"off".as_ptr());
            UnicodeString::startsWith(check, t_2.live()) != 0
        } {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<False>(
                FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>),
            );
        }
        // Ex: skeleton as
        // .### rounding-mode-half-up group-min2
        if {
            rt::temp!(t_3, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_3.p(), c"min2".as_ptr());
            UnicodeString::startsWith(check, t_3.live()) != 0
        } {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_min2_string_57610(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        // Ex: skeleton as
        // .### rounding-mode-half-up group-on-aligned
        if {
            rt::temp!(t_4, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_4.p(), c"on-aligned".as_ptr());
            UnicodeString::startsWith(check, t_4.live()) != 0
        } {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_always_string_57900(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
    }
    // Ex: skeleton as
    // .###
    DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_auto_string_dedf1(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    )
}

pub static UseGroupingFromSkeleton_group: rt::Global<*const i8> = rt::Global::new(c"group-".as_ptr());

/// Parse currency code from skeleton. For example, skeleton as
/// "currency/TWD .00 rounding-mode-half-up unit-width-full-name;"
pub unsafe fn CurrencyFromSkeleton(ret: *mut UnicodeString, skeleton: *const UnicodeString) {
    let mut index: i32 = {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), CurrencyFromSkeleton_currency.p() as *const i8);
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
    };
    if index < 0 {
        icu_78_ctor_i8_ptr_e511e(ret, rt::EMPTY.as_ptr());
        return;
    }
    index = index.wrapping_add(9);
    tempSubString(ret, skeleton, index, 3);
}

pub static CurrencyFromSkeleton_currency: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"currency/"));

impl JSNumberFormat {
    pub unsafe fn NumberingSystemFromSkeleton(ret: *mut UnicodeString, skeleton: *const UnicodeString) {
        let mut begin: i32 = {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(
                t_1.p(),
                JSNumberFormat_NumberingSystemFromSkeleton_numbering_system.p() as *const i8,
            );
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
        };
        if begin < 0 {
            icu_78_ctor_i8_ptr_e511e(ret, c"latn".as_ptr());
            return;
        }
        begin = begin.wrapping_add(17);
        let end: i32 = {
            rt::temp!(t_2, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_2.p(), c" ".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_i32_const(skeleton, t_2.live(), begin)
        };
        if end <= begin {
            tempSubString(ret, skeleton, begin, i32::MAX);
        } else {
            UnicodeString::tempSubStringBetween(ret, skeleton, begin, end);
        }
    }
}

pub static JSNumberFormat_NumberingSystemFromSkeleton_numbering_system: rt::Const<[i8; 18]> =
    rt::Const::new(rt::chars(b"numbering-system/"));

/// Return CurrencySign as string based on skeleton.
pub unsafe fn CurrencySignString(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String_> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-always" OR
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-except-zero"
    if {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), c"sign-accounting".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_accounting_string_b2783(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_standard_string_a77fc(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    )
}

/// Return UnitDisplay as string based on skeleton.
pub unsafe fn UnitDisplayString(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String_> {
    // Ex: skeleton as
    // "unit/length-meter .### rounding-mode-half-up unit-width-full-name"
    if {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), c"unit-width-full-name".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_long_string_3756f(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // Ex: skeleton as
    // "unit/length-meter .### rounding-mode-half-up unit-width-narrow".
    if {
        rt::temp!(t_2, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_2.p(), c"unit-width-narrow".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_narrow_string_dcee5(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // Ex: skeleton as
    // "unit/length-foot .### rounding-mode-half-up"
    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_short_string_8b845(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    )
}

impl Intl {
    /// Parse Notation from skeleton.
    pub unsafe fn NotationFromSkeleton(skeleton: *const UnicodeString) -> Intl_Notation {
        // Ex: skeleton as
        // "scientific .### rounding-mode-half-up"
        if {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), c"scientific".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
        } {
            return intl_notation::SCIENTIFIC;
        }
        // Ex: skeleton as
        // "engineering .### rounding-mode-half-up"
        if {
            rt::temp!(t_2, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_2.p(), c"engineering".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live()) >= 0
        } {
            return intl_notation::ENGINEERING;
        }
        // Ex: skeleton as
        // "compact-short .### rounding-mode-half-up" or
        // "compact-long .### rounding-mode-half-up
        if {
            rt::temp!(t_3, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_3.p(), c"compact-".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_3.live()) >= 0
        } {
            return intl_notation::COMPACT;
        }
        // Ex: skeleton as
        // "unit/length-foot .### rounding-mode-half-up"
        intl_notation::STANDARD
    }

    pub unsafe fn NotationAsString(isolate: *mut Isolate, notation: Intl_Notation) -> DirectHandle<String_> {
        match notation {
            intl_notation::SCIENTIFIC => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_scientific_string_278f5(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            intl_notation::ENGINEERING => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_engineering_string_00e32(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            intl_notation::COMPACT => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_compact_string_8fa1e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            intl_notation::STANDARD => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_standard_string_a77fc(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Return CompactString as string based on skeleton.
    pub unsafe fn CompactDisplayString(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String_> {
        // Ex: skeleton as
        // "compact-long .### rounding-mode-half-up"
        if {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), c"compact-long".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
        } {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_long_string_3756f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        // Ex: skeleton as
        // "compact-short .### rounding-mode-half-up"
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_short_string_8b845(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
    }
}

/// Return SignDisplay as string based on skeleton.
pub unsafe fn SignDisplayString(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String_> {
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-never"
    if {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), c"sign-never".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_never_string_4bad4(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // Ex: skeleton as
    // ".### rounding-mode-half-up sign-always" or
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-always"
    if {
        rt::temp!(t_2, UnicodeString);
        rt::temp!(t_3, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_2.p(), c"sign-always".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live()) >= 0
            || UnicodeString::indexOf_UnicodeString_ref_const(skeleton, {
                icu_78_ctor_i8_ptr_e511e(t_3.p(), c"sign-accounting-always".as_ptr());
                t_3.live()
            }) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_always_string_57900(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // Ex: skeleton as
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-except-zero" or
    // "currency/TWD .00 rounding-mode-half-up sign-except-zero"
    if {
        rt::temp!(t_4, UnicodeString);
        rt::temp!(t_5, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_4.p(), c"sign-accounting-except-zero".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_4.live()) >= 0
            || UnicodeString::indexOf_UnicodeString_ref_const(skeleton, {
                icu_78_ctor_i8_ptr_e511e(t_5.p(), c"sign-except-zero".as_ptr());
                t_5.live()
            }) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_exceptZero_string_0502d(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // Ex: skeleton as
    // ".### rounding-mode-half-up sign-negative" or
    // "currency/TWD .00 rounding-mode-half-up sign-accounting-negative"
    if {
        rt::temp!(t_6, UnicodeString);
        rt::temp!(t_7, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_6.p(), c"sign-accounting-negative".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_6.live()) >= 0
            || UnicodeString::indexOf_UnicodeString_ref_const(skeleton, {
                icu_78_ctor_i8_ptr_e511e(t_7.p(), c"sign-negative".as_ptr());
                t_7.live()
            }) >= 0
    } {
        return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_negative_string_3498d(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_auto_string_dedf1(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    )
}

impl JSNumberFormat {
    /// Return RoundingMode as string based on skeleton.
    pub unsafe fn RoundingModeString(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<String_> {
        let start: i32 = {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), *JSNumberFormat_RoundingModeString_rounding_mode.p());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
        };
        if start >= 0 {
            rt::local!(check, UnicodeString);
            tempSubString(check, skeleton, start.wrapping_add(14), i32::MAX);
            let _check = rt::guard(check);
            // Ex: skeleton as
            // .### rounding-mode-ceiling
            if {
                rt::temp!(t_2, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_2.p(), c"ceiling".as_ptr());
                UnicodeString::startsWith(check, t_2.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_ceil_string_75666(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-down
            if {
                rt::temp!(t_3, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_3.p(), c"down".as_ptr());
                UnicodeString::startsWith(check, t_3.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_trunc_string_17564(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-floor
            if {
                rt::temp!(t_4, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_4.p(), c"floor".as_ptr());
                UnicodeString::startsWith(check, t_4.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_floor_string_a3a1c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-half-ceiling
            if {
                rt::temp!(t_5, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_5.p(), c"half-ceiling".as_ptr());
                UnicodeString::startsWith(check, t_5.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_halfCeil_string_f08ef(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-half-down
            if {
                rt::temp!(t_6, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_6.p(), c"half-down".as_ptr());
                UnicodeString::startsWith(check, t_6.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_halfTrunc_string_35295(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-half-floor
            if {
                rt::temp!(t_7, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_7.p(), c"half-floor".as_ptr());
                UnicodeString::startsWith(check, t_7.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_halfFloor_string_41292(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-half-up
            if {
                rt::temp!(t_8, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_8.p(), c"half-up".as_ptr());
                UnicodeString::startsWith(check, t_8.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_halfExpand_string_56f88(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            // Ex: skeleton as
            // .### rounding-mode-up
            if {
                rt::temp!(t_9, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_9.p(), c"up".as_ptr());
                UnicodeString::startsWith(check, t_9.live()) != 0
            } {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_expand_string_b88b4(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        // Ex: skeleton as
        // .###
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_halfEven_string_735b0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
    }
}

pub static JSNumberFormat_RoundingModeString_rounding_mode: rt::Global<*const i8> =
    rt::Global::new(c"rounding-mode-".as_ptr());

impl JSNumberFormat {
    pub unsafe fn RoundingIncrement(isolate: *mut Isolate, skeleton: *const UnicodeString) -> DirectHandle<Object> {
        let mut cur: i32 = {
            rt::temp!(t_1, UnicodeString);
            UnicodeString::ctor_u16_array_void(
                t_1.p(),
                (const { &rt::utf16::<21>("precision-increment/") }).as_ptr() as *const [u16; 21],
            );
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
        };
        if cur < 0 {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1),
            );
        }
        cur = cur.wrapping_add(20); // length of "precision-increment/"
        let mut increment: i32 = 0;
        while cur < UnicodeString::length(skeleton) {
            let c = UnicodeString::op_index(skeleton, cur);
            cur = cur.wrapping_add(1);
            if c == 46 {
                continue;
            }
            if !IsDecimalDigit(c as u32) {
                break;
            }
            increment = increment.wrapping_mul(10).wrapping_add((c as i32).wrapping_sub(b'0' as i32));
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                increment,
            ),
        )
    }

    /// Return RoundingPriority as string based on skeleton.
    pub unsafe fn RoundingPriorityString(
        isolate: *mut Isolate,
        skeleton: *const UnicodeString,
    ) -> DirectHandle<String_> {
        let mut found: i32 = 0;
        // If #r or @r is followed by a SPACE or in the end of line.
        if {
            rt::temp!(t_1, UnicodeString);
            rt::temp!(t_2, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), c"#r".as_ptr());
            found = UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live());
            found >= 0 || {
                icu_78_ctor_i8_ptr_e511e(t_2.p(), c"@r".as_ptr());
                found = UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live());
                found
            } >= 0
        } {
            if found.wrapping_add(2) == UnicodeString::length(skeleton)
                || UnicodeString::op_index(skeleton, found.wrapping_add(2)) == b' ' as u16
            {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_morePrecision_string_9a79e(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        // If #s or @s is followed by a SPACE or in the end of line.
        if {
            rt::temp!(t_3, UnicodeString);
            rt::temp!(t_4, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_3.p(), c"#s".as_ptr());
            found = UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_3.live());
            found >= 0 || {
                icu_78_ctor_i8_ptr_e511e(t_4.p(), c"@s".as_ptr());
                found = UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_4.live());
                found
            } >= 0
        } {
            if found.wrapping_add(2) == UnicodeString::length(skeleton)
                || UnicodeString::op_index(skeleton, found.wrapping_add(2)) == b' ' as u16
            {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_lessPrecision_string_2f1bd(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_auto_string_dedf1(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
    }

    /// Return trailingZeroDisplay as string based on skeleton.
    pub unsafe fn TrailingZeroDisplayString(
        isolate: *mut Isolate,
        skeleton: *const UnicodeString,
    ) -> DirectHandle<String_> {
        let mut found: i32 = 0;
        if {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), c"/w".as_ptr());
            found = UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live());
            found >= 0
        } {
            if found.wrapping_add(2) == UnicodeString::length(skeleton)
                || UnicodeString::op_index(skeleton, found.wrapping_add(2)) == b' ' as u16
            {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_stripIfInteger_string_34521(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_auto_string_dedf1(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
    }

    /// Helper functions shared with JSPluralRules.
    /// Return the minimum integer digits by counting the number of '0' after
    /// "integer-width/*" in the skeleton.
    /// Ex: Return 15 for skeleton as
    /// “currency/TWD .00 rounding-mode-half-up integer-width/*000000000000000”
    ///                                                                 1
    ///                                                        123456789012345
    /// Return default value as 1 if there are no "integer-width/*".
    pub unsafe fn MinimumIntegerDigitsFromSkeleton(skeleton: *const UnicodeString) -> i32 {
        // count the number of 0 after "integer-width/*"
        rt::local!(search, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(search, c"integer-width/*".as_ptr());
        let _search = rt::guard(search);
        let mut index = UnicodeString::indexOf_UnicodeString_ref_const(skeleton, search);
        if index < 0 {
            // return 1 if cannot find it.
            return 1;
        }
        index = index.wrapping_add(UnicodeString::length(search));
        let mut matched: i32 = 0;
        while index < UnicodeString::length(skeleton) && UnicodeString::op_index(skeleton, index) == b'0' as u16 {
            matched = matched.wrapping_add(1);
            index = index.wrapping_add(1);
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
    pub unsafe fn FractionDigitsFromSkeleton(
        skeleton: *const UnicodeString,
        minimum: *mut i32,
        maximum: *mut i32,
    ) -> bool {
        let mut index: i32 = {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), c".".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
        };
        if index < 0 {
            // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#precision
            // Note that the stem . is considered valid and is equivalent to
            // precision-integer.
            // Also, if there are "precision-increment/" but no "." we consider both
            // minimum and maximum fraction digits as 0.
            if {
                rt::temp!(t_2, UnicodeString);
                rt::temp!(t_3, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_2.p(), c"precision-integer".as_ptr());
                UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live()) >= 0
                    || UnicodeString::indexOf_UnicodeString_ref_const(skeleton, {
                        icu_78_ctor_i8_ptr_e511e(t_3.p(), c"precision-increment/".as_ptr());
                        t_3.live()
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
        while index < UnicodeString::length(skeleton) && IsDecimalDigit(UnicodeString::op_index(skeleton, index) as u32)
        {
            *minimum = (*minimum).wrapping_add(1);
            index = index.wrapping_add(1);
        }
        *maximum = *minimum;
        while index < UnicodeString::length(skeleton) && UnicodeString::op_index(skeleton, index) == b'#' as u16 {
            *maximum = (*maximum).wrapping_add(1);
            index = index.wrapping_add(1);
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
    pub unsafe fn SignificantDigitsFromSkeleton(
        skeleton: *const UnicodeString,
        minimum: *mut i32,
        maximum: *mut i32,
    ) -> bool {
        let mut index: i32 = {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), c"@".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live())
        };
        if index < 0 {
            return false;
        }
        *minimum = 1;
        index = index.wrapping_add(1); // skip the first '@'
        while index < UnicodeString::length(skeleton) && UnicodeString::op_index(skeleton, index) == b'@' as u16 {
            *minimum = (*minimum).wrapping_add(1);
            index = index.wrapping_add(1);
        }
        *maximum = *minimum;
        while index < UnicodeString::length(skeleton) && UnicodeString::op_index(skeleton, index) == b'#' as u16 {
            *maximum = (*maximum).wrapping_add(1);
            index = index.wrapping_add(1);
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
pub unsafe fn UnitFromSkeleton(ret: *mut basic_string<i8>, skeleton: *const UnicodeString) {
    rt::local!(str_, basic_string<i8>);
    <basic_string<i8>>::ctor(str_);
    let _str = rt::guard(str_);
    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(str_, UnicodeString::toUTF8String_string(skeleton, str_));
    let mut begin = <basic_string<i8>>::find_string_view_0(str_, *UnitFromSkeleton_kSearch.p(), 0);
    if begin == usize::MAX {
        // Special case for "percent".
        if <basic_string<i8>>::find_i8_ptr_usize_const(str_, c"percent".as_ptr(), 0) != usize::MAX {
            <basic_string<i8>>::ctor_0(ret, c"percent".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    // Find the end of the subtype.
    let mut end = <basic_string<i8>>::find(str_, b' ' as i8, begin);
    // Ex:
    // "unit/acre .### rounding-mode-half-up"
    //       b   e
    // Ex:
    // "unit/milliliter-per-acre .### rounding-mode-half-up"
    //       b                  e
    if end == usize::MAX {
        end = <basic_string<i8>>::__Cr_size_const_a6eef(str_);
    }
    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(ret, str_, begin, end.wrapping_sub(begin));
}

pub static UnitFromSkeleton_kSearch: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"unit/".as_ptr(),
        __size_: 5,
        _of: std::marker::PhantomData,
    });

pub unsafe fn StyleFromSkeleton(skeleton: *const UnicodeString) -> Style {
    if {
        rt::temp!(t_1, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_1.p(), c"currency/".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_1.live()) >= 0
    } {
        return style::CURRENCY;
    }
    if {
        rt::temp!(t_2, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_2.p(), c"percent".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_2.live()) >= 0
    } {
        // percent precision-integer rounding-mode-half-up scale/100
        if {
            rt::temp!(t_3, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_3.p(), c"scale/100".as_ptr());
            UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_3.live()) >= 0
        } {
            return style::PERCENT;
        } else {
            return style::UNIT;
        }
    }
    // Before ICU68: "measure-unit/", since ICU68 "unit/"
    if {
        rt::temp!(t_4, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(t_4.p(), c"unit/".as_ptr());
        UnicodeString::indexOf_UnicodeString_ref_const(skeleton, t_4.live()) >= 0
    } {
        return style::UNIT;
    }
    style::DECIMAL
}

impl JSNumberFormat {
    pub unsafe fn SetDigitOptionsToFormatter(
        ret: *mut UnlocalizedNumberFormatter,
        settings: *const UnlocalizedNumberFormatter,
        digit_options: *const Intl_NumberFormatDigitOptions,
    ) {
        rt::local!(result, UnlocalizedNumberFormatter);
        roundingMode_const(
            result,
            settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
            ToUNumberFormatRoundingMode((*digit_options).rounding_mode),
        );
        let _result = rt::guard(result);
        if (*digit_options).minimum_integer_digits > 1 {
            {
                let mut t_2 = rt::room!(IntegerWidth);
                rt::temp!(t_1, UnlocalizedNumberFormatter);
                number_integerWidth_IntegerWidth_ref_const_d7a4d(
                    t_1.p(),
                    result as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    {
                        t_2 = rt::same_bytes(zeroFillTo((*digit_options).minimum_integer_digits));
                        &raw const t_2
                    },
                );
                op_assign_UnlocalizedNumberFormatter_ref(result, t_1.live());
            }
        }
        let mut precision: Precision = rt::same_bytes(unlimited());
        let mut relaxed = false;
        let on_3 = (*digit_options).rounding_type;
        match on_3 {
            intl_rounding_type::kSignificantDigits => {
                precision = rt::same_bytes(minMaxSignificantDigits(
                    (*digit_options).minimum_significant_digits,
                    (*digit_options).maximum_significant_digits,
                ));
            }
            intl_rounding_type::kFractionDigits => {
                precision = rt::same_bytes::<_, FractionPrecision>(minMaxFraction(
                    (*digit_options).minimum_fraction_digits,
                    (*digit_options).maximum_fraction_digits,
                ))
                .base;
            }
            intl_rounding_type::kMorePrecision | intl_rounding_type::kLessPrecision => {
                if on_3 == intl_rounding_type::kMorePrecision {
                    relaxed = true;
                }
                precision = rt::same_bytes(withSignificantDigits(
                    &rt::same_bytes::<_, FractionPrecision>(minMaxFraction(
                        (*digit_options).minimum_fraction_digits,
                        (*digit_options).maximum_fraction_digits,
                    )),
                    (*digit_options).minimum_significant_digits,
                    (*digit_options).maximum_significant_digits,
                    if relaxed { UNUM_ROUNDING_PRIORITY_RELAXED } else { UNUM_ROUNDING_PRIORITY_STRICT },
                ));
            }
            _ => {}
        }
        if (*digit_options).rounding_increment != 1 {
            precision = rt::same_bytes(withMinFraction(
                &rt::same_bytes::<_, IncrementPrecision>(incrementExact(
                    (*digit_options).rounding_increment as usize,
                    (*digit_options).maximum_fraction_digits.wrapping_neg() as i16,
                )),
                (*digit_options).minimum_fraction_digits,
            ));
        }
        if (*digit_options).trailing_zero_display == intl_trailing_zero_display::kStripIfInteger {
            precision = rt::same_bytes(trailingZeroDisplay(&raw const precision, UNUM_TRAILING_ZERO_HIDE_IF_WHOLE));
        }
        number_precision_Precision_ref_const_fe53b(
            ret,
            result as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
            &raw const precision,
        );
    }

    /// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
    /// static
    /// https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, number_format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let mut status = U_ZERO_ERROR;
        let mut fmt = Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
            Self::icu_number_formatter(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _fmt = rt::guard(&raw mut fmt);
        rt::local!(skeleton, UnicodeString);
        toSkeleton(
            skeleton,
            Managed_Ptr::<LocalizedNumberFormatter>::op_arrow(&raw mut fmt)
                as *const NumberFormatterSettings<LocalizedNumberFormatter>,
            &raw mut status,
        );
        let _skeleton = rt::guard(skeleton);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::local!(numberingSystem_ustr, UnicodeString);
        Self::NumberingSystemFromSkeleton(numberingSystem_ustr, skeleton);
        let _numberingSystem_ustr = rt::guard(numberingSystem_ustr);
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
        //    [[RoundingIncrement]]           "roundingIncrement"
        //    [[RoundingMode]]                "roundingMode"
        //    [[ComputedRoundingPriority]]    "roundingPriority"
        //    [[TrailingZeroDisplay]]         "trailingZeroDisplay"

        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(locale), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, options, factory->locale_string(), locale, Just(kDontThrow)) .FromJust()");
        let mut numberingSystem_string = DirectHandle::<String_>::new();
        rt::check!(
            Intl::ToString(isolate, numberingSystem_ustr)
                .internal_ToHandle_T_const_35_257d1(&raw mut numberingSystem_string),
            V8_Fatal,
            c"Intl::ToString(isolate, numberingSystem_ustr) .ToHandle(&numberingSystem_string)"
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(numberingSystem_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, options, factory->numberingSystem_string(), numberingSystem_string, Just(kDontThrow)) .FromJust()");
        let style = StyleFromSkeleton(skeleton);
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_style_string_b38fd(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(StyleAsString(isolate, style)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->style_string(), StyleAsString(isolate, style), Just(kDontThrow)) .FromJust()");
        rt::local!(currency_ustr, UnicodeString);
        CurrencyFromSkeleton(currency_ustr, skeleton);
        let _currency_ustr = rt::guard(currency_ustr);
        if UnicodeString::isEmpty(currency_ustr) == 0 {
            let mut currency_string = DirectHandle::<String_>::new();
            rt::check!(
                Intl::ToString(isolate, currency_ustr).internal_ToHandle_T_const_35_257d1(&raw mut currency_string),
                V8_Fatal,
                c"Intl::ToString(isolate, currency_ustr).ToHandle(&currency_string)"
            );
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_currency_string_438f5(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(currency_string), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty(isolate, options, factory->currency_string(), currency_string, Just(kDontThrow)) .FromJust()");
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_currencyDisplay_string_be617(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(CurrencyDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->currencyDisplay_string(), CurrencyDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_currencySign_string_484b1(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(CurrencySignString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->currencySign_string(), CurrencySignString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        if style == style::UNIT {
            rt::local!(unit, basic_string<i8>);
            UnitFromSkeleton(unit, skeleton);
            let _unit = rt::guard(unit);
            if !<basic_string<i8>>::__Cr_empty_const_672c8(unit) {
                rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_unit_string_039e9(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(Isolate::factory(isolate) as *mut FactoryBase<Factory>, <basic_string<i8>>::__Cr_c_str_const_e0295(unit), allocation_type::kYoung)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->unit_string(), isolate->factory()->NewStringFromAsciiChecked(unit.c_str()), Just(kDontThrow)) .FromJust()");
            }
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_unitDisplay_string_be5a0(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(UnitDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->unitDisplay_string(), UnitDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_minimumIntegerDigits_string_77b8c(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, Self::MinimumIntegerDigitsFromSkeleton(skeleton))), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumIntegerDigits_string(), factory->NewNumberFromInt(MinimumIntegerDigitsFromSkeleton(skeleton)), Just(kDontThrow)) .FromJust()");
        let mut mnsd: i32 = 0;
        let mut mxsd: i32 = 0;
        let mut mnfd: i32 = 0;
        let mut mxfd: i32 = 0;
        if Self::FractionDigitsFromSkeleton(skeleton, &raw mut mnfd, &raw mut mxfd) {
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_minimumFractionDigits_string_17217(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, mnfd)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumFractionDigits_string(), factory->NewNumberFromInt(mnfd), Just(kDontThrow)) .FromJust()");
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_maximumFractionDigits_string_1a20c(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, mxfd)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->maximumFractionDigits_string(), factory->NewNumberFromInt(mxfd), Just(kDontThrow)) .FromJust()");
        }
        if Self::SignificantDigitsFromSkeleton(skeleton, &raw mut mnsd, &raw mut mxsd) {
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_minimumSignificantDigits_string_a9bf0(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, mnsd)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->minimumSignificantDigits_string(), factory->NewNumberFromInt(mnsd), Just(kDontThrow)) .FromJust()");
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_maximumSignificantDigits_string_3bb93(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, mxsd)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->maximumSignificantDigits_string(), factory->NewNumberFromInt(mxsd), Just(kDontThrow)) .FromJust()");
        }
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_useGrouping_string_4266a(factory as *mut FactoryBase<Factory>)), UseGroupingFromSkeleton(isolate, skeleton), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->useGrouping_string(), UseGroupingFromSkeleton(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        let notation = Intl::NotationFromSkeleton(skeleton);
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_notation_string_43281(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Intl::NotationAsString(isolate, notation)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->notation_string(), Intl::NotationAsString(isolate, notation), Just(kDontThrow)) .FromJust()");
        // Only output compactDisplay when notation is compact.
        if notation == intl_notation::COMPACT {
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_compactDisplay_string_1f4ca(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Intl::CompactDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->compactDisplay_string(), Intl::CompactDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        }
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_signDisplay_string_5569a(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(SignDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->signDisplay_string(), SignDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_roundingIncrement_string_07407(factory as *mut FactoryBase<Factory>)), Self::RoundingIncrement(isolate, skeleton), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingIncrement_string(), RoundingIncrement(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_roundingMode_string_e1a70(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Self::RoundingModeString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingMode_string(), RoundingModeString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_roundingPriority_string_917c2(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Self::RoundingPriorityString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->roundingPriority_string(), RoundingPriorityString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options), DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_trailingZeroDisplay_string_d5786(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::new_T_669::<String_>(Self::TrailingZeroDisplayString(isolate, skeleton)), v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow))), V8_Fatal, c"JSReceiver::CreateDataProperty( isolate, options, factory->trailingZeroDisplay_string(), TrailingZeroDisplayString(isolate, skeleton), Just(kDontThrow)) .FromJust()");
        options
    }

    /// https://tc39.es/ecma402/#sec-unwrapnumberformat
    pub unsafe fn UnwrapNumberFormat(
        isolate: *mut Isolate,
        format_holder: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        // old code copy from NumberFormat::Unwrap that has no spec comment and
        // compiled but fail unit tests.
        let native_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
            <internal_Tagged_c3d49<Context>>::internal_new_T_768_2b277::<NativeContext>(Context::native_context(
                Isolate::context(isolate).op_arrow(),
            )),
            isolate,
        );
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::intl_number_format_function(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut object = DirectHandle::<Object>::new();
        if !Intl::LegacyUnwrapReceiver(
            isolate,
            format_holder,
            constructor,
            IsJSNumberFormat_Tagged_HeapObject(format_holder.internal_op_deref_const_6bcd5().base),
        )
        .internal_To_T_const_289_0bbc7(&raw mut object)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. If ... or nf does not have an [[InitializedNumberFormat]] internal slot,
        // then
        if !IsJSNumberFormat(object.internal_op_deref_const_1a7e3()) {
            // a. Throw a TypeError exception.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<String_, JSReceiver>(
                        Isolate::factory(isolate),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"UnwrapNumberFormat".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        format_holder,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return nf.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(internal_Cast_T_SourceLocation_520_cef79::<Object, Self>(
            object,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    /// https://tc39.es/ecma402/#sec-initializenumberformat
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !CoerceOptionsToObject(isolate, options_obj, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 3. Let opt be a new Record.
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        rt::local!(numbering_system_str, basic_string<i8>);
        <basic_string<i8>>::ctor(numbering_system_str);
        let _numbering_system_str = rt::guard(numbering_system_str);
        // 6. Let _numberingSystem_ be ? GetOption(_options_, `"numberingSystem"`,
        //    `"string"`, *undefined*, *undefined*).
        let maybe_numberingSystem =
            Intl::GetNumberingSystem_Isolate_ptr(isolate, options, service, numbering_system_str);
        // 7. If _numberingSystem_ is not *undefined*, then
        // 8. If _numberingSystem_ does not match the
        //    `(3*8alphanum) *("-" (3*8alphanum))` sequence, throw a *RangeError*
        //     exception.
        if maybe_numberingSystem.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 9. Let localeData be %NumberFormat%.[[LocaleData]].
        // 10. Let r be ResolveLocale(%NumberFormat%.[[AvailableLocales]],
        // requestedLocales, opt,  %NumberFormat%.[[RelevantExtensionKeys]],
        // localeData).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_3, [basic_string<i8>; 1]);
            rt::temp!(t_2, set_string);
            rt::temp!(t_1, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                <basic_string<i8>>::ctor_0(
                                    t_3.p() as *mut basic_string<i8>,
                                    c"nu".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            } as *const basic_string<i8>,
                            __size_: 1,
                        },
                        rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                    );
                    t_2.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_1.live(), r)
        } {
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
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut status = U_ZERO_ERROR;
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_numberingSystem) {
            let nu_extension_it =
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"nu".as_ptr() as *const [i8; 3]);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                nu_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                    &raw const nu_extension_it,
                ))
                .second,
                numbering_system_str,
            ) && Intl::IsValidNumberingSystem(numbering_system_str)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_5, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_5, c"nu".as_ptr());
                        *v_5
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // 9. Set numberFormat.[[Locale]] to r.[[locale]].
        rt::local!(maybe_locale_str, Maybe<basic_string<i8>>);
        Intl::ToLanguageTag(maybe_locale_str, icu_locale);
        let _maybe_locale_str = rt::guard(maybe_locale_str);
        if Maybe::<basic_string<i8>>::v8_IsEmpty_const_0dcf9(maybe_locale_str) {
            return MaybeDirectHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String_> = {
            rt::temp!(t_6, basic_string<i8>);
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Maybe::<basic_string<i8>>::v8_FromJust_const_731d2(t_6.p(), maybe_locale_str);
                        t_6.live()
                    }),
                    allocation_type::kYoung,
                ),
            )
        };
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_numberingSystem)
            && Intl::IsValidNumberingSystem(numbering_system_str)
        {
            setUnicodeKeywordValue(
                icu_locale,
                {
                    rt::local!(v_7, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_7, c"nu".as_ptr());
                    *v_7
                },
                StringPiece::new_string_ref(numbering_system_str),
                &raw mut status,
            );
        }
        rt::local!(numbering_system, basic_string<i8>);
        Intl::GetNumberingSystem(numbering_system, icu_locale);
        let _numbering_system = rt::guard(numbering_system);
        // 11. Let dataLocale be r.[[dataLocale]].

        rt::local!(settings, UnlocalizedNumberFormatter);
        {
            rt::temp!(t_8, UnlocalizedNumberFormatter);
            *t_8.p() = rt::zeroed!(UnlocalizedNumberFormatter);
            UnlocalizedNumberFormatter::ctor(t_8.p());
            number_roundingMode_UNumberFormatRoundingMode_daca7(
                settings,
                t_8.live() as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                UNUM_ROUND_HALFUP,
            );
        }
        let _settings = rt::guard(settings);
        // For 'latn' numbering system, skip the adoptSymbols which would cause
        // 10.1%-13.7% of regression of JSTests/Intl-NewIntlNumberFormat
        // See crbug/1052751 so we skip calling adoptSymbols and depending on the
        // default instead.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(numbering_system)
            && !op_eq_i8_char_traits_i8_allocator_i8(numbering_system, c"latn".as_ptr())
        {
            {
                rt::temp!(t_9, UnlocalizedNumberFormatter);
                number_adoptSymbols_NumberingSystem_ptr_const_89a44(
                    t_9.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    createInstanceByName(<basic_string<i8>>::__Cr_c_str_const_e0295(numbering_system), &raw mut status),
                );
                op_assign_UnlocalizedNumberFormatter_ref(settings, t_9.live());
            }
        }
        // ==== Start SetNumberFormatUnitOptions ====
        // 3. Let style be ? GetOption(options, "style", "string",  « "decimal",
        // "percent", "currency", "unit" », "decimal").

        let maybe_style = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_style_string_b38fd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"decimal".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"percent".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"currency".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"unit".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                __elems_: [style::DECIMAL, style::PERCENT, style::CURRENCY, style::UNIT],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(style::DECIMAL),
        );
        if maybe_style.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let style = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_style);
        // 4. Set intlObj.[[Style]] to style.

        // 5. Let currency be ? GetOption(options, "currency", "string", undefined,
        // undefined).
        let mut currency_str = DirectHandle::<String_>::new();
        let found_currency = GetStringOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_currency_string_438f5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut currency_str,
        );
        if found_currency.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        rt::local!(currency, basic_string<i8>);
        <basic_string<i8>>::ctor(currency);
        let _currency = rt::guard(currency);
        // 6. If currency is not undefined, then
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found_currency) {
            {
                rt::temp!(t_10, basic_string<i8>);
                String_::ToStdString(t_10.p(), currency_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(currency, t_10.live());
            }
            // 6. a. If the result of IsWellFormedCurrencyCode(currency) is false,
            // throw a RangeError exception.
            if !IsWellFormedCurrencyCode(currency) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_MessageTemplate_T_T_1090::<String_, String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            Factory::NewStringFromStaticChars::<14>(
                                factory,
                                c"currency code".as_ptr() as *const [i8; 14],
                                allocation_type::kYoung,
                            ),
                            currency_str,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        } else {
            // 7. If style is "currency" and currency is undefined, throw a TypeError
            // exception.
            if style == style::CURRENCY {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kCurrencyCode)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 8. Let currencyDisplay be ? GetOption(options, "currencyDisplay",
        // "string", « "code",  "symbol", "name", "narrowSymbol" », "symbol").
        let maybe_currency_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_currencyDisplay_string_be617(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"code".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"symbol".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"name".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"narrowSymbol".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                __elems_: [
                    currency_display::CODE,
                    currency_display::SYMBOL,
                    currency_display::NAME,
                    currency_display::NARROW_SYMBOL,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(currency_display::SYMBOL),
        );
        if maybe_currency_display.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let currency_display = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_currency_display);
        // 9. Let currencySign be ? GetOption(options, "currencySign", "string", «
        // "standard",  "accounting" », "standard").
        let maybe_currency_sign = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_currencySign_string_484b1(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"standard".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"accounting".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [currency_sign::STANDARD, currency_sign::ACCOUNTING],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(currency_sign::STANDARD),
        );
        if maybe_currency_sign.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let currency_sign = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_currency_sign);
        // 10. Let unit be ? GetOption(options, "unit", "string", undefined,
        // undefined).
        let mut unit_str = DirectHandle::<String_>::new();
        let found_unit = GetStringOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_unit_string_039e9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut unit_str,
        );
        if found_unit.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        rt::local!(unit_pair, pair<MeasureUnit, MeasureUnit>);
        pair::<MeasureUnit, MeasureUnit>::ctor_6fae(unit_pair);
        let _unit_pair = rt::guard(unit_pair);
        // 11. If unit is not undefined, then
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found_unit) {
            rt::local!(unit_stdstr, basic_string<i8>);
            String_::ToStdString(unit_stdstr, unit_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _unit_stdstr = rt::guard(unit_stdstr);
            // 11.a If the result of IsWellFormedUnitIdentifier(unit) is false, throw a
            // RangeError exception.
            rt::local!(maybe_wellformed_unit, Maybe_pair_MeasureUnit_MeasureUnit);
            IsWellFormedUnitIdentifier(maybe_wellformed_unit, isolate, <basic_string<i8>>::to_string_view(unit_stdstr));
            let _maybe_wellformed_unit = rt::guard(maybe_wellformed_unit);
            if Maybe_pair_MeasureUnit_MeasureUnit::v8_IsNothing_const_6c7a1(maybe_wellformed_unit) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_MessageTemplate_T_T_1090::<String_, String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalidUnit,
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                factory as *mut FactoryBase<Factory>,
                                service,
                                allocation_type::kYoung,
                            ),
                            unit_str,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            {
                rt::temp!(t_11, pair<MeasureUnit, MeasureUnit>);
                Maybe_pair_MeasureUnit_MeasureUnit::v8_FromJust_const_f300b(t_11.p(), maybe_wellformed_unit);
                pair::<MeasureUnit, MeasureUnit>::op_assign_pair_MeasureUnit_MeasureUnit_ref(unit_pair, t_11.live());
            }
        } else {
            // 12. If style is "unit" and unit is undefined, throw a TypeError
            // exception.
            if style == style::UNIT {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                            Isolate::factory(isolate),
                            message_template::kInvalidUnit,
                            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                                factory as *mut FactoryBase<Factory>,
                                service,
                                allocation_type::kYoung,
                            ),
                            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 13. Let unitDisplay be ? GetOption(options, "unitDisplay", "string", «
        // "short", "narrow", "long" »,  "short").
        let maybe_unit_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_unitDisplay_string_be5a0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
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
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [unit_display::SHORT, unit_display::NARROW, unit_display::LONG],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(unit_display::SHORT),
        );
        if maybe_unit_display.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let unit_display = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_unit_display);
        // 14. If style is "currency", then
        rt::local!(currency_ustr, UnicodeString);
        UnicodeString::ctor(currency_ustr);
        let _currency_ustr = rt::guard(currency_ustr);
        if style == style::CURRENCY {
            // 14.a. If currency is undefined, throw a TypeError exception.
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found_currency) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kCurrencyCode)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
            // 14.a. Let currency be the result of converting currency to upper case as
            //    specified in 6.1
            transform(
                <basic_string<i8>>::__Cr_begin_97e26(currency),
                <basic_string<i8>>::end(currency),
                <basic_string<i8>>::__Cr_begin_97e26(currency),
                Some(toupper),
            );
            {
                rt::temp!(t_12, UnicodeString);
                icu_78_ctor_i8_ptr_e511e(t_12.p(), <basic_string<i8>>::__Cr_c_str_const_e0295(currency));
                icu_78_op_assign_UnicodeString_ref_c40d1(currency_ustr, t_12.live());
            }
            // 14.b. Set numberFormat.[[Currency]] to currency.
            if UnicodeString::isEmpty(currency_ustr) == 0 {
                let mut currency_string = DirectHandle::<String_>::new();
                if !Intl::ToString(isolate, currency_ustr).internal_To_T_const_85_50569(&raw mut currency_string) {
                    return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
                }
                {
                    rt::temp!(t_15, ConstChar16Ptr);
                    rt::temp!(t_14, CurrencyUnit);
                    rt::temp!(t_13, UnlocalizedNumberFormatter);
                    number_unit_MeasureUnit_ref_const_380e8(
                        t_13.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        {
                            ctor_ConstChar16Ptr(
                                t_14.p(),
                                {
                                    *t_15.p() = ConstChar16Ptr::new(UnicodeString::getBuffer(currency_ustr));
                                    t_15.live()
                                },
                                &raw mut status,
                            );
                            t_14.live()
                        } as *const MeasureUnit,
                    );
                    op_assign_UnlocalizedNumberFormatter_ref(settings, t_13.live());
                }
                // 14.c Set intlObj.[[CurrencyDisplay]] to currencyDisplay.
                // The default unitWidth is SHORT in ICU and that mapped from
                // Symbol so we can skip the setting for optimization.
                if currency_display != currency_display::SYMBOL {
                    {
                        rt::temp!(t_16, UnlocalizedNumberFormatter);
                        unitWidth_const(
                            t_16.p(),
                            settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                            ToUNumberUnitWidth_CurrencyDisplay(currency_display),
                        );
                        op_assign_UnlocalizedNumberFormatter_ref(settings, t_16.live());
                    }
                }
            }
        }
        // 15. If style is "unit", then
        if style == style::UNIT {
            // Track newer style "unit".
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kNumberFormatStyleUnit);
            rt::local!(none, MeasureUnit);
            icu_78_ctor_b53b6(none);
            let _none = rt::guard(none);
            // 13.b Set intlObj.[[Unit]] to unit.
            if MeasureUnit::op_ne(&raw const (*unit_pair).first, none as *const UObject) {
                {
                    rt::temp!(t_17, UnlocalizedNumberFormatter);
                    number_unit_MeasureUnit_ref_const_380e8(
                        t_17.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        &raw const (*unit_pair).first,
                    );
                    op_assign_UnlocalizedNumberFormatter_ref(settings, t_17.live());
                }
            }
            if MeasureUnit::op_ne(&raw const (*unit_pair).second, none as *const UObject) {
                {
                    rt::temp!(t_18, UnlocalizedNumberFormatter);
                    perUnit(
                        t_18.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        &raw const (*unit_pair).second,
                    );
                    op_assign_UnlocalizedNumberFormatter_ref(settings, t_18.live());
                }
            }
            // The default unitWidth is SHORT in ICU and that mapped from
            // Symbol so we can skip the setting for optimization.
            if unit_display != unit_display::SHORT {
                {
                    rt::temp!(t_19, UnlocalizedNumberFormatter);
                    unitWidth_const(
                        t_19.p(),
                        settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                        ToUNumberUnitWidth(unit_display),
                    );
                    op_assign_UnlocalizedNumberFormatter_ref(settings, t_19.live());
                }
            }
        }
        // === End of SetNumberFormatUnitOptions

        if style == style::PERCENT {
            {
                rt::temp!(t_22, MeasureUnit);
                rt::temp!(t_21, UnlocalizedNumberFormatter);
                rt::temp!(t_23, Scale);
                rt::temp!(t_20, UnlocalizedNumberFormatter);
                scale(
                    t_20.p(),
                    {
                        number_unit_MeasureUnit_ref_const_380e8(
                            t_21.p(),
                            settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                            {
                                getPercent(t_22.p());
                                t_22.live()
                            },
                        );
                        t_21.live()
                    } as *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    {
                        powerOfTen(t_23.p(), 2);
                        t_23.live()
                    },
                );
                op_assign_UnlocalizedNumberFormatter_ref(settings, t_20.live());
            }
        }
        let mut notation = intl_notation::STANDARD;
        // xx. Let notation be ? GetOption(options, "notation", "string", «
        // "standard", "scientific",  "engineering", "compact" », "standard").
        if !Maybe::<i32>::v8_To_T_const_78c1d(
            &GetStringOption_span_const_string_view(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_notation_string_43281(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                service,
                span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"standard".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"scientific".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"engineering".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"compact".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ])),
                __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                    __elems_: [
                        intl_notation::STANDARD,
                        intl_notation::SCIENTIFIC,
                        intl_notation::ENGINEERING,
                        intl_notation::COMPACT,
                    ],
                }),
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_notation::STANDARD),
            ),
            &raw mut notation,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // xx. Set numberFormat.[[Notation]] to notation.

        // xx. If style is *"currency"* and *"notation"* is *"standard"*, then
        let mnfd_default: i32;
        let mut mxfd_default: i32;
        if style == style::CURRENCY && notation == intl_notation::STANDARD {
            // b. Let cDigits be CurrencyDigits(currency).
            let c_digits = CurrencyDigits(currency_ustr);
            // c. Let mnfdDefault be cDigits.
            // d. Let mxfdDefault be cDigits.
            mnfd_default = c_digits;
            mxfd_default = c_digits;
            // 17. Else,
        } else {
            // a. Let mnfdDefault be 0.
            mnfd_default = 0;
            // b. If style is "percent", then
            if style == style::PERCENT {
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
        let maybe_digit_options = Intl::SetNumberFormatDigitOptions(
            isolate,
            options,
            mnfd_default,
            mxfd_default,
            notation == intl_notation::COMPACT,
            service,
        );
        if Maybe::<Intl_NumberFormatDigitOptions>::v8_IsEmpty_const_0dcf9(&raw const maybe_digit_options) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let digit_options =
            Maybe::<Intl_NumberFormatDigitOptions>::v8_FromJust_const_4ae7b(&raw const maybe_digit_options);
        // 13. If roundingIncrement is not 1, set mxfdDefault to mnfdDefault.
        if digit_options.rounding_increment != 1 {
            mxfd_default = mnfd_default;
        }
        // 14. Set intlObj.[[RoundingIncrement]] to roundingIncrement.

        // 15. Set intlObj.[[RoundingMode]] to roundingMode.

        // 16. Set intlObj.[[TrailingZeroDisplay]] to trailingZeroDisplay.
        {
            rt::temp!(t_24, UnlocalizedNumberFormatter);
            Self::SetDigitOptionsToFormatter(t_24.p(), settings, &raw const digit_options);
            op_assign_UnlocalizedNumberFormatter_ref(settings, t_24.live());
        }
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_compactDisplay_string_1f4ca(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [intl_compact_display::SHORT, intl_compact_display::LONG],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_compact_display::SHORT),
        );
        if maybe_compact_display.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let compact_display = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_compact_display);
        // The default notation in ICU is Simple, which mapped from STANDARD
        // so we can skip setting it.
        if notation != intl_notation::STANDARD {
            {
                let mut t_26 = rt::room!(Notation);
                rt::temp!(t_25, UnlocalizedNumberFormatter);
                crate::imports::notation(
                    t_25.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    {
                        t_26 = Intl::ToICUNotation(notation, compact_display);
                        &raw const t_26
                    },
                );
                op_assign_UnlocalizedNumberFormatter_ref(settings, t_25.live());
            }
        }
        // 28. Let defaultUseGrouping be "auto".
        let mut default_use_grouping = use_grouping::AUTO;
        // 29. If notation is "compact", then
        if notation == intl_notation::COMPACT {
            // a. Set numberFormat.[[CompactDisplay]] to compactDisplay.
            // Done in above together
            // b. Set defaultUseGrouping to "min2".
            default_use_grouping = use_grouping::MIN2;
        }
        // 30. Let useGrouping be ? GetStringOrBooleanOption(options, "useGrouping",
        // « "min2", "auto", "always" », "always", false, defaultUseGrouping).
        let maybe_use_grouping = GetStringOrBooleanOption_UseGrouping(
            isolate,
            options,
            c"useGrouping".as_ptr(),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"min2".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"auto".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"always".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [use_grouping::MIN2, use_grouping::AUTO, use_grouping::ALWAYS],
            }),
            /* trueValue */ use_grouping::ALWAYS,
            /* falseValue */ use_grouping::OFF,
            default_use_grouping,
        ); // fallbackValue
        if maybe_use_grouping.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let use_grouping = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_use_grouping);
        // 31. Set numberFormat.[[UseGrouping]] to useGrouping.
        if use_grouping != use_grouping::AUTO {
            {
                rt::temp!(t_27, UnlocalizedNumberFormatter);
                number_grouping_UNumberGroupingStrategy_const_fc6bf(
                    t_27.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    ToUNumberGroupingStrategy(use_grouping),
                );
                op_assign_UnlocalizedNumberFormatter_ref(settings, t_27.live());
            }
        }
        // 32. Let signDisplay be ? GetOption(options, "signDisplay", "string", «
        // "auto", "never", "always",  "exceptZero", "negative" », "auto").
        let maybe_sign_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_signDisplay_string_5569a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<5>(&to_array_const_string_view_5(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"auto".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"never".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"always".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"exceptZero".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"negative".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<5>(&__Cr_array_b7f31::<i32, 5> {
                __elems_: [
                    sign_display::AUTO,
                    sign_display::NEVER,
                    sign_display::ALWAYS,
                    sign_display::EXCEPT_ZERO,
                    sign_display::NEGATIVE,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(sign_display::AUTO),
        );
        if maybe_sign_display.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let sign_display = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_sign_display);
        // 33. Set numberFormat.[[SignDisplay]] to signDisplay.
        // The default sign in ICU is UNUM_SIGN_AUTO which is mapped from
        // SignDisplay::AUTO and CurrencySign::STANDARD so we can skip setting
        // under that values for optimization.
        if sign_display != sign_display::AUTO || currency_sign != currency_sign::STANDARD {
            {
                rt::temp!(t_28, UnlocalizedNumberFormatter);
                number_sign_UNumberSignDisplay_const_462db(
                    t_28.p(),
                    settings as *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
                    ToUNumberSignDisplay(sign_display, currency_sign),
                );
                op_assign_UnlocalizedNumberFormatter_ref(settings, t_28.live());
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
        rt::local!(fmt, LocalizedNumberFormatter);
        locale_const(fmt, settings, icu_locale);
        let _fmt = rt::guard(fmt);
        let managed_number_formatter = Managed::<LocalizedNumberFormatter>::From_shared_ptr_LocalizedNumberFormatter(
            isolate,
            0,
            make_shared_4656(fmt),
            allocation_type::kYoung,
        );
        // Now all properties are ready, so we can allocate the result object.
        let number_format =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_locale(
            number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_number_formatter(
            number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_number_formatter.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_bound_format(
            number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_JSFunction_Undefined::internal_new_T_674_418ab::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>)
                    .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 31. Return numberFormat.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(number_format)
    }
}

/// TODO(567827593): Remove once fixed in ICU.
pub const kMaxIcuFormattedDigits: u32 = 999_000;

pub unsafe fn ExceedsMaxIcuFormattedDigits(string: DirectHandle<String_>) -> bool {
    String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > kMaxIcuFormattedDigits
}

pub unsafe fn SignedStringLength_DirectHandle_String_(string: DirectHandle<String_>) -> i32 {
    let unsigned_length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _cmp = CmpLEImpl_u32_u32(unsigned_length, String_::kMaxLength);
    rt::check!(_cmp, V8_Fatal, c"unsigned_length <= String::kMaxLength");
    unsigned_length as i32
}

pub unsafe fn SignedStringLength_Handle_String_(string: Handle<String_>) -> i32 {
    let unsigned_length = String_::length(string.internal_op_arrow_const_e867b().op_arrow());
    let _cmp = CmpLEImpl_u32_u32(unsigned_length, String_::kMaxLength);
    rt::check!(_cmp, V8_Fatal, c"unsigned_length <= String::kMaxLength");
    unsigned_length as i32
}

pub unsafe fn FormatDecimalString(
    ret: *mut FormattedNumber,
    isolate: *mut Isolate,
    lfmt: *const LocalizedNumberFormatter,
    mut string: Handle<String_>,
    status: *mut UErrorCode,
) {
    string = String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
    if ExceedsMaxIcuFormattedDigits(DirectHandle::<String_>::internal_new_T_674_f08ef(string)) {
        *status = U_ILLEGAL_ARGUMENT_ERROR;
        *ret = FormattedNumber::new();
        return;
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.internal_op_arrow_const_e867b().op_arrow(), &raw const no_gc);
    let length = SignedStringLength_Handle_String_(string);
    if String__FlatContent::IsOneByte(&raw const flat) {
        let char_buffer = String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8;
        formatDecimal(ret, lfmt, StringPiece::new_i8_ptr(char_buffer, length), status);
        return;
    }
    rt::local!(converted, basic_string<i8>);
    String_::ToStdString(converted, string.internal_op_arrow_const_e867b().op_arrow());
    let _converted = rt::guard(converted);
    formatDecimal(ret, lfmt, StringPiece::new_string_ref(converted), status);
}

impl IntlMathematicalValue {
    pub unsafe fn IsNaN(this: *const Self) -> bool { IsNaN((*this).value_.internal_op_deref_const_2e33d()) }

    pub unsafe fn ToString(this: *const Self, isolate: *mut Isolate) -> MaybeHandle<String_> {
        if IsNumber((*this).value_.internal_op_deref_const_2e33d()) {
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    DirectHandle::<Object>::internal_new_T_674_f08ef((*this).value_),
                    number_cache_mode::kBoth,
                ),
            );
        }
        if IsBigInt((*this).value_.internal_op_deref_const_2e33d()) {
            return BigInt::ToString(
                isolate,
                DirectHandle::<BigInt>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    Object,
                    BigInt,
                >(
                    (*this).value_, SourceLocation::CurrentIfDebug()
                )),
                10,
                kThrowOnError,
            );
        }
        MaybeHandle::<String_>::new_T_39::<String_>(internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
            (*this).value_,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

pub unsafe fn IcuFormatNumber(
    ret: *mut Maybe<FormattedNumber>,
    isolate: *mut Isolate,
    lfmt: *const LocalizedNumberFormatter,
    numeric_obj: Handle<Object>,
) {
    let mut formatted = FormattedNumber::new();
    let _formatted = rt::guard(&raw mut formatted);
    // If it is BigInt, handle it differently.
    let mut status = U_ZERO_ERROR;
    if IsBigInt(numeric_obj.internal_op_deref_const_2e33d()) {
        let big_int =
            internal_Cast_T_SourceLocation_520_d4b93::<Object, BigInt>(numeric_obj, SourceLocation::CurrentIfDebug());
        let mut big_int_string = Handle::<String_>::new();
        if !BigInt::ToString(isolate, DirectHandle::<BigInt>::internal_new_T_674_f08ef(big_int), 10, kThrowOnError)
            .internal_To_T_const_80_722a3(&raw mut big_int_string)
        {
            *ret = Maybe::<FormattedNumber>::v8_new_NullMaybeType_470d0(kNullMaybe);
            return;
        }
        if ExceedsMaxIcuFormattedDigits(DirectHandle::<String_>::internal_new_T_674_f08ef(big_int_string)) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<FormattedNumber>::v8_new_NullMaybeType_470d0(kNullMaybe);
            return;
        }
        big_int_string = String_::Flatten_String__Handle(isolate, big_int_string, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat,
            big_int_string.internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let length = SignedStringLength_Handle_String_(big_int_string);
        let char_buffer = String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8;
        {
            rt::temp!(t_1, FormattedNumber);
            formatDecimal(t_1.p(), lfmt, StringPiece::new_i8_ptr(char_buffer, length), &raw mut status);
            op_assign_FormattedNumber_ref(&raw mut formatted, t_1.live());
        }
    } else if IsString(numeric_obj.internal_op_deref_const_2e33d()) {
        // TODO(ftang) Correct the handling of string after the resolution of
        // https://github.com/tc39/proposal-intl-numberformat-v3/pull/82
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(numeric_obj, SourceLocation::CurrentIfDebug()),
            allocation_type::kYoung,
        ));
        if ExceedsMaxIcuFormattedDigits(string) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<FormattedNumber>::v8_new_NullMaybeType_470d0(kNullMaybe);
            return;
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat,
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let length = SignedStringLength_DirectHandle_String_(string);
        if String__FlatContent::IsOneByte(&raw const flat) {
            let char_buffer = String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8;
            {
                rt::temp!(t_2, FormattedNumber);
                formatDecimal(t_2.p(), lfmt, StringPiece::new_i8_ptr(char_buffer, length), &raw mut status);
                op_assign_FormattedNumber_ref(&raw mut formatted, t_2.live());
            }
        } else {
            // We may have two bytes string such as "漢 123456789".substring(2)
            // The value will be "123456789" only in ASCII range, but encoded
            // in two bytes string.
            // ICU accepts UTF8 string, so if the source is two-byte encoded,
            // copy into a UTF8 string via ToStdString.
            rt::local!(std_string, basic_string<i8>);
            String_::ToStdString(std_string, string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _std_string = rt::guard(std_string);
            {
                rt::temp!(t_3, FormattedNumber);
                formatDecimal(t_3.p(), lfmt, StringPiece::new_string_ref(std_string), &raw mut status);
                op_assign_FormattedNumber_ref(&raw mut formatted, t_3.live());
            }
        }
    } else {
        let number: f64 = if IsNaN(numeric_obj.internal_op_deref_const_2e33d()) {
            f64::NAN
        } else {
            Object::NumberValue_Tagged_Object(numeric_obj.internal_op_deref_const_2e33d())
        };
        {
            rt::temp!(t_4, FormattedNumber);
            formatDouble(t_4.p(), lfmt, number, &raw mut status);
            op_assign_FormattedNumber_ref(&raw mut formatted, t_4.live());
        }
    }
    if U_FAILURE(status) != 0 {
        // This happen because of icu data trimming trim out "unit".
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8641
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        *ret = Maybe::<FormattedNumber>::v8_new_NullMaybeType_470d0(kNullMaybe);
        return;
    }
    Just_FormattedNumber(ret, &raw mut formatted);
}

impl IntlMathematicalValue {
    pub unsafe fn FormatNumeric(
        ret: *mut Maybe<FormattedNumber>,
        isolate: *mut Isolate,
        lfmt: *const LocalizedNumberFormatter,
        x: *const Self,
    ) {
        if IsString((*x).value_.internal_op_deref_const_2e33d()) {
            let mut string = Handle::<String_>::new();
            if !Self::ToString(x, isolate).internal_To_T_const_80_722a3(&raw mut string) {
                *ret = Maybe::<FormattedNumber>::v8_new_NullMaybeType_470d0(kNullMaybe);
                return;
            }
            let mut status = U_ZERO_ERROR;
            rt::local!(result, FormattedNumber);
            FormatDecimalString(result, isolate, lfmt, string, &raw mut status);
            let _result = rt::guard(result);
            if U_FAILURE(status) != 0 {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                *ret = Maybe::<FormattedNumber>::v8_new_NullMaybeType_470d0(kNullMaybe);
                return;
            }
            Just_FormattedNumber(ret, result);
            return;
        }
        rt::check!(
            IsNumber((*x).value_.internal_op_deref_const_2e33d())
                || IsBigInt((*x).value_.internal_op_deref_const_2e33d()),
            V8_Fatal,
            c"IsNumber(*x.value_) || IsBigInt(*x.value_)"
        );
        IcuFormatNumber(ret, isolate, lfmt, (*x).value_);
    }

    pub unsafe fn FormatRange(
        ret: *mut Maybe<FormattedNumberRange>,
        isolate: *mut Isolate,
        number_range_format: *const LocalizedNumberRangeFormatter,
        x: *const Self,
        y: *const Self,
    ) {
        rt::local!(x_formatable, Formattable);
        icu_78_ctor_d25a7(x_formatable);
        let _x_formatable = rt::guard(x_formatable);
        if {
            rt::temp!(t_1, Maybe<Formattable>);
            Self::ToFormattable(t_1.p(), x, isolate);
            !Maybe::<Formattable>::To_Formattable_ptr(t_1.live(), x_formatable)
        } {
            *ret = Maybe::<FormattedNumberRange>::v8_new_NullMaybeType_c3774(kNullMaybe);
            return;
        }
        rt::local!(y_formatable, Formattable);
        icu_78_ctor_d25a7(y_formatable);
        let _y_formatable = rt::guard(y_formatable);
        if {
            rt::temp!(t_2, Maybe<Formattable>);
            Self::ToFormattable(t_2.p(), y, isolate);
            !Maybe::<Formattable>::To_Formattable_ptr(t_2.live(), y_formatable)
        } {
            *ret = Maybe::<FormattedNumberRange>::v8_new_NullMaybeType_c3774(kNullMaybe);
            return;
        }
        let mut status = U_ZERO_ERROR;
        rt::local!(result, FormattedNumberRange);
        formatFormattableRange(result, number_range_format, x_formatable, y_formatable, &raw mut status);
        let _result = rt::guard(result);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<FormattedNumberRange>::v8_new_NullMaybeType_c3774(kNullMaybe);
            return;
        }
        Just_FormattedNumberRange(ret, result);
    }
}

/// Return the index of the end of leading white space or line terminator
/// and the index of the start of trailing white space or line terminator.
pub unsafe fn FindLeadingAndTrailingWhiteSpaceOrLineTerminator_u8(src: base_Vector_d161b<u8>) -> pair<i32, i32> {
    let mut leading_end: usize = 0;
    // Find the length of leading StrWhiteSpaceChar.
    while leading_end < src.size() && IsWhiteSpaceOrLineTerminator(*src.at(leading_end) as u32) {
        leading_end = leading_end.wrapping_add(1);
    }
    let mut trailing_start = src.size();
    // Find the start of the trailing StrWhiteSpaceChar
    while trailing_start > leading_end && IsWhiteSpaceOrLineTerminator(*src.at(trailing_start.wrapping_sub(1)) as u32) {
        trailing_start = trailing_start.wrapping_sub(1);
    }
    pair::<i32, i32>::new_usize_usize_0(__Cr_make_pair_T_T_525_9be21::<usize, usize>(leading_end, trailing_start))
}

pub unsafe fn FindLeadingAndTrailingWhiteSpaceOrLineTerminator_u16(src: base_Vector_d161b<u16>) -> pair<i32, i32> {
    let mut leading_end: usize = 0;
    // Find the length of leading StrWhiteSpaceChar.
    while leading_end < src.size() && IsWhiteSpaceOrLineTerminator(*src.at(leading_end) as u32) {
        leading_end = leading_end.wrapping_add(1);
    }
    let mut trailing_start = src.size();
    // Find the start of the trailing StrWhiteSpaceChar
    while trailing_start > leading_end && IsWhiteSpaceOrLineTerminator(*src.at(trailing_start.wrapping_sub(1)) as u32) {
        trailing_start = trailing_start.wrapping_sub(1);
    }
    pair::<i32, i32>::new_usize_usize_0(__Cr_make_pair_T_T_525_9be21::<usize, usize>(leading_end, trailing_start))
}

pub unsafe fn TrimWhiteSpaceOrLineTerminator(isolate: *mut Isolate, mut string: Handle<String_>) -> Handle<String_> {
    string = String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
    let mut whitespace_offsets = pair::<i32, u32>::new_160a();
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut flat, string.internal_op_arrow_const_e867b().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const flat) {
            pair::<i32, u32>::op_assign_i32_i32_0(
                &raw mut whitespace_offsets,
                &mut FindLeadingAndTrailingWhiteSpaceOrLineTerminator_u8(String__FlatContent::ToOneByteVector(
                    &raw const flat,
                )),
            );
        } else {
            pair::<i32, u32>::op_assign_i32_i32_0(
                &raw mut whitespace_offsets,
                &mut FindLeadingAndTrailingWhiteSpaceOrLineTerminator_u16(String__FlatContent::ToUC16Vector(
                    &raw const flat,
                )),
            );
        }
    }
    if whitespace_offsets.first == 0
        && String_::length(string.internal_op_arrow_const_e867b().op_arrow()) == whitespace_offsets.second
    {
        return string;
    }
    Factory::NewSubString_String__Handle(
        Isolate::factory(isolate),
        string,
        whitespace_offsets.first as u32,
        whitespace_offsets.second,
    )
}

impl IntlMathematicalValue {
    /// https://tc39.es/ecma262/#sec-tointlmathematicalvalue
    pub unsafe fn From(isolate: *mut Isolate, value: Handle<Object>) -> Maybe<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let primValue be ? ToPrimitive(value, number).
        let mut prim_value = Handle::<Object>::new();
        if IsJSReceiver(value.internal_op_deref_const_2e33d()) {
            if !JSReceiver::ToPrimitive_Handle(
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug()),
                to_primitive_hint::kNumber,
            )
            .internal_To_T_const_80_722a3(&raw mut prim_value)
            {
                return Maybe::<Self>::v8_new_NullMaybeType_46d85(kNullMaybe);
            }
        } else {
            prim_value = value;
        }
        let mut result = Self::new();
        // 2. If Type(primValue) is BigInt, return the mathematical value of
        // primValue.
        if IsBigInt(prim_value.internal_op_deref_const_2e33d()) {
            result.value_ = prim_value;
            result.approx_ = BigInt::AsInt64(
                internal_Cast_T_SourceLocation_520_d4b93::<Object, BigInt>(
                    prim_value,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                std::ptr::null_mut::<bool>(),
            ) as f64;
            return v8_Just_T_140_d378b::<Self>(result);
        }
        if IsOddball(prim_value.internal_op_deref_const_2e33d()) {
            prim_value = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(Oddball::ToNumber(
                isolate,
                DirectHandle::<Oddball>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    Object,
                    Oddball,
                >(
                    prim_value, SourceLocation::CurrentIfDebug()
                )),
            ));
        }
        if IsNumber(prim_value.internal_op_deref_const_2e33d()) {
            result.value_ = prim_value;
            result.approx_ = Object::NumberValue_Tagged_Object(prim_value.internal_op_deref_const_2e33d());
            return v8_Just_T_140_d378b::<Self>(result);
        }
        if !IsString(prim_value.internal_op_deref_const_2e33d()) {
            // No need to convert from Number to String, just call ToNumber.
            if !Object::ToNumber_Object_Handle(isolate, prim_value)
                .internal_To_T_const_80_6436d::<Object>(&raw mut result.value_)
            {
                return Maybe::<Self>::v8_new_NullMaybeType_46d85(kNullMaybe);
            }
            result.approx_ = Object::NumberValue_Tagged_Object(result.value_.internal_op_deref_const_2e33d());
            return v8_Just_T_140_d378b::<Self>(result);
        }
        let mut string =
            internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(prim_value, SourceLocation::CurrentIfDebug());
        string = TrimWhiteSpaceOrLineTerminator(isolate, string);
        if String_::length(string.internal_op_arrow_const_e867b().op_arrow()) == 0 {
            result.value_ = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::zero(), isolate));
            result.approx_ = 0.0;
            return v8_Just_T_140_d378b::<Self>(result);
        }
        // We may have a NonDecimalIntegerLiteral:
        if 2 < String_::length(string.internal_op_arrow_const_e867b().op_arrow())
            && String_::Get(string.internal_op_arrow_const_e867b().op_arrow(), 0) == b'0' as u16
        {
            let ch = String_::Get(string.internal_op_arrow_const_e867b().op_arrow(), 1);
            if ch == b'b' as u16
                || ch == b'B' as u16
                || ch == b'o' as u16
                || ch == b'O' as u16
                || ch == b'x' as u16
                || ch == b'X' as u16
            {
                result.approx_ = StringToDouble_Isolate_ptr(
                    isolate,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(string),
                    ALLOW_NON_DECIMAL_PREFIX,
                    0.0,
                );
                // If approx is within the precision, just return as Number.
                if result.approx_ < kMaxSafeInteger {
                    result.value_ = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumber::<0>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            result.approx_,
                        ),
                    );
                    return v8_Just_T_140_d378b::<Self>(result);
                }
                // Otherwise return the BigInt
                let maybe_bigint = StringToBigInt(isolate, DirectHandle::<String_>::internal_new_T_674_f08ef(string));
                // If the parsing of BigInt fail, return nan
                if !maybe_bigint.internal_ToHandle_T_const_64_87d7b::<Object>(&raw mut result.value_) {
                    if Isolate::has_exception(isolate) {
                        return Nothing_IntlMathematicalValue();
                    }
                    result.value_ = Handle::<Object>::new_T_172::<HeapNumber>(
                        FactoryBase::<Factory>::internal_nan_value_cf2f3(factory as *mut FactoryBase<Factory>),
                    );
                }
                return v8_Just_T_140_d378b::<Self>(result);
            }
        }
        // If it does not fit StrDecimalLiteral StrWhiteSpace_opt, StringToDouble will
        // parse it as NaN, in that case, return NaN.
        result.approx_ = StringToDouble_Isolate_ptr(
            isolate,
            DirectHandle::<String_>::internal_new_T_674_f08ef(string),
            NO_CONVERSION_FLAG,
            0.0,
        );
        if isnan_f64(result.approx_) {
            result.value_ = Handle::<Object>::new_T_172::<HeapNumber>(
                FactoryBase::<Factory>::internal_nan_value_cf2f3(factory as *mut FactoryBase<Factory>),
            );
            return v8_Just_T_140_d378b::<Self>(result);
        }
        // Handle Infinity / +Infinity / -Infinity
        if !isfinite_f64(result.approx_) {
            if result.approx_ < 0.0 {
                result.value_ = Handle::<Object>::new_T_172::<HeapNumber>(
                    FactoryBase::<Factory>::internal_minus_infinity_value_f8bf7(factory as *mut FactoryBase<Factory>),
                );
            } else {
                result.value_ = Handle::<Object>::new_T_172::<HeapNumber>(
                    FactoryBase::<Factory>::internal_infinity_value_ce223(factory as *mut FactoryBase<Factory>),
                );
            }
            return v8_Just_T_140_d378b::<Self>(result);
        }
        // At this point, str is for sure fit
        // "StrNumericLiteral StrWhiteSpace_opt" excluding "(+|-)?Infinity"
        result.value_ = Handle::<Object>::new_T_172::<String_>(string);
        v8_Just_T_140_d378b::<Self>(result)
    }

    pub unsafe fn ToFormattable(ret: *mut Maybe<Formattable>, this: *const Self, isolate: *mut Isolate) {
        if IsNumber((*this).value_.internal_op_deref_const_2e33d()) {
            {
                rt::temp!(t_1, Formattable);
                icu_78_ctor_f64(t_1.p(), (*this).approx_);
                Just_Formattable_148(ret, t_1.live());
            }
            return;
        }
        let mut string = DirectHandle::<String_>::new();
        if !Self::ToString(this, isolate).internal_To_T_const_85_50569(&raw mut string) {
            Maybe::<Formattable>::v8_ctor_NullMaybeType_e952d(ret, kNullMaybe);
            return;
        }
        if ExceedsMaxIcuFormattedDigits(string) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<Formattable>::v8_ctor_NullMaybeType_e952d(ret, kNullMaybe);
            return;
        }
        let mut status = U_ZERO_ERROR;
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut flat,
                string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            let length = SignedStringLength_DirectHandle_String_(string);
            if String__FlatContent::IsOneByte(&raw const flat) {
                rt::local!(result, Formattable);
                ctor_StringPiece(
                    result,
                    StringPiece::new_i8_ptr(
                        String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8,
                        length,
                    ),
                    &raw mut status,
                );
                let _result = rt::guard(result);
                if U_SUCCESS(status) != 0 {
                    Just_Formattable(ret, result);
                    return;
                }
            } else {
                rt::local!(converted, basic_string<i8>);
                String_::ToStdString(converted, string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                let _converted = rt::guard(converted);
                rt::local!(result, Formattable);
                ctor_StringPiece(result, StringPiece::new_string_ref(converted), &raw mut status);
                let _result_2 = rt::guard(result);
                if U_SUCCESS(status) != 0 {
                    Just_Formattable(ret, result);
                    return;
                }
            }
        }
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        Maybe::<Formattable>::v8_ctor_NullMaybeType_e952d(ret, kNullMaybe);
    }
}

pub unsafe fn cmp_NumberFormatSpan(a: NumberFormatSpan, b: NumberFormatSpan) -> bool {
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

pub unsafe fn cmp_NumberFormatSpan_plain(p0: *const NumberFormatSpan, p1: *const NumberFormatSpan) -> bool {
    cmp_NumberFormatSpan(*p0, *p1)
}

/// Flattens a list of possibly-overlapping "regions" to a list of
/// non-overlapping "parts". At least one of the input regions must span the
/// entire space of possible indexes. The regions parameter will sorted in-place
/// according to some criteria; this is done for performance to avoid copying the
/// input.
pub unsafe fn FlattenRegionsToParts(ret: *mut vector_NumberFormatSpan, regions: *mut vector_NumberFormatSpan) {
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
    __Cr_sort_T_T_fn_946_1f387::<NumberFormatSpan>(
        vector_NumberFormatSpan::begin(regions),
        vector_NumberFormatSpan::end(regions),
        Some(cmp_NumberFormatSpan_plain),
    );
    let mut overlapping_region_index_stack = vector_ElementOfImplCorpusType::new();
    let _overlapping_region_index_stack = rt::guard(&raw mut overlapping_region_index_stack);
    // At least one item in regions must be a region spanning the entire string.
    // Due to the sorting above, the first item in the vector will be one of them.
    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(&raw mut overlapping_region_index_stack, 0);
    let mut top_region = *vector_NumberFormatSpan::__Cr_at_usize_ca7ed(regions, 0);
    let mut region_iterator: usize = 1;
    let entire_size = top_region.end_pos;
    *ret = vector_NumberFormatSpan::new();
    let _out_parts = rt::guard(ret);
    // The "climber" is a cursor that advances from left to right climbing "up"
    // and "down" the mountains. Whenever the climber moves to the right, that
    // represents an item of output.
    let mut climber: i32 = 0;
    while climber < entire_size {
        let next_region_begin_pos: i32 = if region_iterator < vector_NumberFormatSpan::size(regions) {
            (*vector_NumberFormatSpan::__Cr_at_usize_ca7ed(regions, region_iterator)).begin_pos
        } else {
            // finish off the rest of the input by proceeding to the end.
            entire_size
        };
        if climber < next_region_begin_pos {
            while top_region.end_pos < next_region_begin_pos {
                if climber < top_region.end_pos {
                    // step down
                    vector_NumberFormatSpan::__Cr_push_back_T_780bf(
                        ret,
                        NumberFormatSpan::new(top_region.field_id, climber, top_region.end_pos),
                    );
                    climber = top_region.end_pos;
                } else {
                    // drop down
                }
                vector_ElementOfImplCorpusType::__Cr_pop_back_a6347(&raw mut overlapping_region_index_stack);
                top_region = *vector_NumberFormatSpan::__Cr_at_usize_ca7ed(
                    regions,
                    *vector_ElementOfImplCorpusType::back(&raw mut overlapping_region_index_stack),
                );
            }
            if climber < next_region_begin_pos {
                // cross a plateau/mesa/valley
                vector_NumberFormatSpan::__Cr_push_back_T_780bf(
                    ret,
                    NumberFormatSpan::new(top_region.field_id, climber, next_region_begin_pos),
                );
                climber = next_region_begin_pos;
            }
        }
        if region_iterator < vector_NumberFormatSpan::size(regions) {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                &raw mut overlapping_region_index_stack,
                region_iterator,
            );
            region_iterator = region_iterator.wrapping_add(1);
            top_region = *vector_NumberFormatSpan::__Cr_at_usize_ca7ed(
                regions,
                *vector_ElementOfImplCorpusType::back(&raw mut overlapping_region_index_stack),
            );
        }
    }
    core::mem::forget(_out_parts);
}

pub unsafe fn ConstructParts(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    result: DirectHandle<JSArray>,
    start_index: i32,
    style_is_unit: bool,
    is_nan: bool,
    output_source: bool,
    output_unit: bool,
    unit: DirectHandle<String_>,
) -> Maybe<i32> {
    let mut status = U_ZERO_ERROR;
    rt::local!(formatted_text, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(formatted_text, formatted, &raw mut status);
    let _formatted_text = rt::guard(formatted_text);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    let length = UnicodeString::length(formatted_text);
    let mut index = start_index;
    if length == 0 {
        return v8_Just_T_140_d378b::<i32>(index);
    }
    let mut regions = vector_NumberFormatSpan::new();
    let _regions = rt::guard(&raw mut regions);
    // Add a "literal" backdrop for the entire string. This will be used if no
    // other region covers some part of the formatted string. It's possible
    // there's another field with exactly the same begin and end as this backdrop,
    // in which case the backdrop's field_id of -1 will give it lower priority.
    vector_NumberFormatSpan::__Cr_push_back_T_780bf(
        &raw mut regions,
        NumberFormatSpan::new(-1, 0, UnicodeString::length(formatted_text)),
    );
    rt::local!(tracker, Intl_FormatRangeSourceTracker);
    Intl_FormatRangeSourceTracker::ctor(tracker);
    {
        rt::local!(cfpos, ConstrainedFieldPosition);
        icu_78_ctor_c9fb0(cfpos);
        let _cfpos = rt::guard(cfpos);
        while ((**(formatted as *const *const FormattedValue_vtable)).nextPosition)(formatted, cfpos, &raw mut status)
            != 0
        {
            let category = ConstrainedFieldPosition::getCategory(cfpos);
            let field = ConstrainedFieldPosition::getField(cfpos);
            let start = ConstrainedFieldPosition::getStart(cfpos);
            let limit = ConstrainedFieldPosition::getLimit(cfpos);
            if category == UFIELD_CATEGORY_NUMBER_RANGE_SPAN as i32 {
                Intl_FormatRangeSourceTracker::Add(tracker, field, start, limit);
            } else {
                vector_NumberFormatSpan::__Cr_push_back_T_780bf(
                    &raw mut regions,
                    NumberFormatSpan::new(field, start, limit),
                );
            }
        }
    }
    rt::local!(parts, vector_NumberFormatSpan);
    FlattenRegionsToParts(parts, &raw mut regions);
    let _parts = rt::guard(parts);
    let mut it = vector_NumberFormatSpan::begin(parts);
    while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
        __Cr_op_cmp_T_T_200_76589::<NumberFormatSpan>(it, vector_NumberFormatSpan::end(parts)),
        _CmpUnspecifiedParam { _empty: 0 },
    ) {
        let part = *it.op_deref();
        let mut field_type_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_literal_string_b2953(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        if part.field_id != -1 {
            if style_is_unit && part.field_id == UNUM_PERCENT_FIELD as i32 {
                // Special case when style is unit.
                field_type_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_unit_string_039e9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            } else {
                field_type_string = Intl::NumberFieldToType(isolate, &raw const part, formatted_text, is_nan);
            }
        }
        let mut substring = DirectHandle::<String_>::new();
        if !Intl::ToString_i32(isolate, formatted_text, part.begin_pos, part.end_pos)
            .internal_To_T_const_289_0bbc7(&raw mut substring)
        {
            return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
        }
        if output_source {
            Intl::AddElement_DirectHandle_String_(
                isolate,
                result,
                index as u32,
                field_type_string,
                substring,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_source_string_897fb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                Intl::SourceString(
                    isolate,
                    Intl_FormatRangeSourceTracker::GetSource(tracker, part.begin_pos, part.end_pos),
                ),
            );
        } else if output_unit {
            Intl::AddElement_DirectHandle_String_(
                isolate,
                result,
                index as u32,
                field_type_string,
                substring,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_unit_string_039e9(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                unit,
            );
        } else {
            Intl::AddElement(isolate, result, index as u32, field_type_string, substring);
        }
        index = index.wrapping_add(1);
        __wrap_iter::<*mut NumberFormatSpan>::__Cr_op_post_inc_i32_623ed(&raw mut it, 0);
    }
    JSObject::ValidateElements(
        isolate,
        <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(result.internal_op_deref_const_6bcd5()),
    );
    v8_Just_T_140_d378b::<i32>(index)
}

impl Intl {
    /// A helper function to implement formatToParts which add element to array
    pub unsafe fn AddNumberElements(
        isolate: *mut Isolate,
        formatted: *const FormattedValue,
        result: DirectHandle<JSArray>,
        start_index: i32,
        unit: DirectHandle<String_>,
    ) -> Maybe<i32> {
        ConstructParts(isolate, formatted, result, start_index, true, false, false, true, unit)
    }
}

/// https://tc39.es/ecma262/#sec-partitionnumberrangepattern
pub unsafe fn PartitionNumberRangePattern_JSArray_FormatRangeToJSArray(
    isolate: *mut Isolate,
    number_format: DirectHandle<JSNumberFormat>,
    start: Handle<Object>,
    end: Handle<Object>,
    func_name: *const i8,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    // 4. Let x be ? ToIntlMathematicalValue(start).
    let mut x = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::v8_To_T_const_14235(&IntlMathematicalValue::From(isolate, start), &raw mut x) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let y be ? ToIntlMathematicalValue(end).
    let mut y = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::v8_To_T_const_14235(&IntlMathematicalValue::From(isolate, end), &raw mut y) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    // 1. If x is not-a-number or y is not-a-number, throw a RangeError exception.
    if IntlMathematicalValue::IsNaN(&raw const x) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<6>(
                        factory,
                        c"start".as_ptr() as *const [i8; 6],
                        allocation_type::kYoung,
                    ),
                    start,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    if IntlMathematicalValue::IsNaN(&raw const y) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<4>(
                        factory,
                        c"end".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    end,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    let mut icu_number_formatter = Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
        JSNumberFormat::icu_number_formatter(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .op_arrow(),
    );
    let _icu_number_formatter = rt::guard(&raw mut icu_number_formatter);
    rt::local!(maybe_range_formatter, Maybe<LocalizedNumberRangeFormatter>);
    JSNumberFormat::GetRangeFormatter(
        maybe_range_formatter,
        isolate,
        JSNumberFormat::locale(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        Managed_Ptr::<LocalizedNumberFormatter>::op_deref(&raw mut icu_number_formatter),
    );
    let _maybe_range_formatter = rt::guard(maybe_range_formatter);
    if Maybe::<LocalizedNumberRangeFormatter>::v8_IsEmpty_const_0dcf9(maybe_range_formatter) {
        return MaybeDirectHandle::<JSArray>::new();
    }
    rt::local!(nrfmt, LocalizedNumberRangeFormatter);
    Maybe::<LocalizedNumberRangeFormatter>::v8_FromJust_const_e5b60(nrfmt, maybe_range_formatter);
    let _nrfmt = rt::guard(nrfmt);
    rt::local!(maybe_formatted, Maybe<FormattedNumberRange>);
    IntlMathematicalValue::FormatRange(maybe_formatted, isolate, nrfmt, &raw const x, &raw const y);
    let _maybe_formatted = rt::guard(maybe_formatted);
    if Maybe::<FormattedNumberRange>::v8_IsEmpty_const_0dcf9(maybe_formatted) {
        return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
    }
    let mut formatted = rt::room!(FormattedNumberRange);
    Maybe::<FormattedNumberRange>::v8_FromJust_4c020(&raw mut formatted, maybe_formatted);
    let _formatted = rt::guard(&raw mut formatted);
    // is_nan
    FormatRangeToJSArray(
        isolate,
        &raw const formatted.base,
        Managed_Ptr::<LocalizedNumberFormatter>::raw(&raw mut icu_number_formatter),
        false,
    )
}

pub unsafe fn PartitionNumberRangePattern_String__FormatToString(
    isolate: *mut Isolate,
    number_format: DirectHandle<JSNumberFormat>,
    start: Handle<Object>,
    end: Handle<Object>,
    func_name: *const i8,
) -> MaybeDirectHandle<String_> {
    let factory = Isolate::factory(isolate);
    // 4. Let x be ? ToIntlMathematicalValue(start).
    let mut x = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::v8_To_T_const_14235(&IntlMathematicalValue::From(isolate, start), &raw mut x) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    // 5. Let y be ? ToIntlMathematicalValue(end).
    let mut y = IntlMathematicalValue::new();
    if !Maybe::<IntlMathematicalValue>::v8_To_T_const_14235(&IntlMathematicalValue::From(isolate, end), &raw mut y) {
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    // 1. If x is not-a-number or y is not-a-number, throw a RangeError exception.
    if IntlMathematicalValue::IsNaN(&raw const x) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<6>(
                        factory,
                        c"start".as_ptr() as *const [i8; 6],
                        allocation_type::kYoung,
                    ),
                    start,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    if IntlMathematicalValue::IsNaN(&raw const y) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__Handle_Object(
                    Isolate::factory(isolate),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<4>(
                        factory,
                        c"end".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    end,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let mut icu_number_formatter = Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
        JSNumberFormat::icu_number_formatter(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .op_arrow(),
    );
    let _icu_number_formatter = rt::guard(&raw mut icu_number_formatter);
    rt::local!(maybe_range_formatter, Maybe<LocalizedNumberRangeFormatter>);
    JSNumberFormat::GetRangeFormatter(
        maybe_range_formatter,
        isolate,
        JSNumberFormat::locale(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        Managed_Ptr::<LocalizedNumberFormatter>::op_deref(&raw mut icu_number_formatter),
    );
    let _maybe_range_formatter = rt::guard(maybe_range_formatter);
    if Maybe::<LocalizedNumberRangeFormatter>::v8_IsEmpty_const_0dcf9(maybe_range_formatter) {
        return MaybeDirectHandle::<String_>::new();
    }
    rt::local!(nrfmt, LocalizedNumberRangeFormatter);
    Maybe::<LocalizedNumberRangeFormatter>::v8_FromJust_const_e5b60(nrfmt, maybe_range_formatter);
    let _nrfmt = rt::guard(nrfmt);
    rt::local!(maybe_formatted, Maybe<FormattedNumberRange>);
    IntlMathematicalValue::FormatRange(maybe_formatted, isolate, nrfmt, &raw const x, &raw const y);
    let _maybe_formatted = rt::guard(maybe_formatted);
    if Maybe::<FormattedNumberRange>::v8_IsEmpty_const_0dcf9(maybe_formatted) {
        return MaybeDirectHandle::<String_>::new_T_259::<String_>(DirectHandle::<String_>::new());
    }
    let mut formatted = rt::room!(FormattedNumberRange);
    Maybe::<FormattedNumberRange>::v8_FromJust_4c020(&raw mut formatted, maybe_formatted);
    let _formatted = rt::guard(&raw mut formatted);
    // is_nan
    FormatToString_LocalizedNumberFormatter_ptr(
        isolate,
        &raw const formatted.base,
        Managed_Ptr::<LocalizedNumberFormatter>::raw(&raw mut icu_number_formatter),
        false,
    )
}

pub unsafe fn FormatToString(isolate: *mut Isolate, formatted: *const FormattedValue) -> MaybeDirectHandle<String_> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
    let _result = rt::guard(result);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Intl::ToString(isolate, result))
}

pub unsafe fn FormatToString_LocalizedNumberFormatter_ptr(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    p3: *const LocalizedNumberFormatter,
    p4: bool,
) -> MaybeDirectHandle<String_> {
    FormatToString(isolate, formatted)
}

pub unsafe fn FormatToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    lfmt: *const LocalizedNumberFormatter,
    is_nan: bool,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    let is_unit: bool = {
        rt::temp!(t_1, UnicodeString);
        toSkeleton(t_1.p(), lfmt as *const NumberFormatterSettings<LocalizedNumberFormatter>, &raw mut status);
        style::UNIT == StyleFromSkeleton(t_1.live())
    };
    rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
    let factory = Isolate::factory(isolate);
    let result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let mut format_to_parts: i32 = 0;
    if !Maybe::<i32>::v8_To_T_const_78c1d(
        &ConstructParts(
            isolate,
            formatted,
            result,
            0,
            is_unit,
            is_nan,
            output_source,
            false,
            DirectHandle::<String_>::new(),
        ),
        &raw mut format_to_parts,
    ) {
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(result)
}

pub unsafe fn FormatRangeToJSArray(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
    lfmt: *const LocalizedNumberFormatter,
    is_nan: bool,
) -> MaybeDirectHandle<JSArray> {
    FormatToJSArray(isolate, formatted, lfmt, is_nan, true)
}

impl JSNumberFormat {
    pub unsafe fn GetRangeFormatter(
        ret: *mut Maybe<LocalizedNumberRangeFormatter>,
        isolate: *mut Isolate,
        locale: internal_Tagged_c3d49<String_>,
        number_formatter: *const LocalizedNumberFormatter,
    ) {
        let mut status = U_ZERO_ERROR;
        rt::local!(perror, UParseError);
        rt::local!(locale_str, basic_string<i8>);
        String_::ToStdString(locale_str, locale.op_arrow());
        let _locale_str = rt::guard(locale_str);
        rt::local!(range_formatter, LocalizedNumberRangeFormatter);
        {
            rt::temp!(t_2, UnlocalizedNumberRangeFormatter);
            rt::temp!(t_4, UnicodeString);
            rt::temp!(t_3, UnlocalizedNumberFormatter);
            rt::temp!(t_1, UnlocalizedNumberRangeFormatter);
            rt::temp!(t_5, Locale);
            numberFormatterBoth(
                t_1.p(),
                {
                    *t_2.p() = rt::zeroed!(UnlocalizedNumberRangeFormatter);
                    UnlocalizedNumberRangeFormatter::ctor(t_2.p());
                    t_2.live()
                } as *mut NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>,
                {
                    forSkeleton(
                        t_3.p(),
                        {
                            toSkeleton(
                                t_4.p(),
                                number_formatter as *const NumberFormatterSettings<LocalizedNumberFormatter>,
                                &raw mut status,
                            );
                            t_4.live()
                        },
                        perror,
                        &raw mut status,
                    );
                    t_3.live()
                },
            );
            number_locale_Locale_ref_7b543(range_formatter, t_1.live(), {
                forLanguageTag(t_5.p(), StringPiece::new_string_ref(locale_str), &raw mut status);
                t_5.live()
            });
        }
        let _range_formatter = rt::guard(range_formatter);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<LocalizedNumberRangeFormatter>::v8_ctor_NullMaybeType_93f4b(ret, kNullMaybe);
            return;
        }
        Just_LocalizedNumberRangeFormatter(ret, range_formatter);
    }

    pub unsafe fn FormatNumeric(
        isolate: *mut Isolate,
        lfmt: *const LocalizedNumberFormatter,
        numeric_obj: Handle<Object>,
    ) -> MaybeDirectHandle<String_> {
        rt::local!(maybe_format, Maybe<FormattedNumber>);
        IcuFormatNumber(maybe_format, isolate, lfmt, numeric_obj);
        let _maybe_format = rt::guard(maybe_format);
        if Maybe::<FormattedNumber>::v8_IsEmpty_const_0dcf9(maybe_format) {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(DirectHandle::<String_>::new());
        }
        let mut formatted = rt::room!(FormattedNumber);
        Maybe::<FormattedNumber>::v8_FromJust_9fd11(&raw mut formatted, maybe_format);
        let _formatted = rt::guard(&raw mut formatted);
        FormatToString(isolate, &raw const formatted.base)
    }

    /// https://tc39.es/ecma262/#sec-number-format-functions
    pub unsafe fn NumberFormatFunction(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        value: Handle<Object>,
    ) -> MaybeDirectHandle<String_> {
        // 4. Let x be ? ToIntlMathematicalValue(value).
        let mut x = IntlMathematicalValue::new();
        if !Maybe::<IntlMathematicalValue>::v8_To_T_const_14235(
            &IntlMathematicalValue::From(isolate, value),
            &raw mut x,
        ) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Return FormatNumeric(nf, x).
        let mut lfmt = Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
            Self::icu_number_formatter(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _lfmt = rt::guard(&raw mut lfmt);
        rt::local!(maybe_formatted, Maybe<FormattedNumber>);
        IntlMathematicalValue::FormatNumeric(
            maybe_formatted,
            isolate,
            Managed_Ptr::<LocalizedNumberFormatter>::raw(&raw mut lfmt),
            &raw const x,
        );
        let _maybe_formatted = rt::guard(maybe_formatted);
        if Maybe::<FormattedNumber>::v8_IsEmpty_const_0dcf9(maybe_formatted) {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(DirectHandle::<String_>::new());
        }
        let mut formatted = rt::room!(FormattedNumber);
        Maybe::<FormattedNumber>::v8_FromJust_9fd11(&raw mut formatted, maybe_formatted);
        let _formatted = rt::guard(&raw mut formatted);
        FormatToString(isolate, &raw const formatted.base)
    }

    pub unsafe fn FormatToParts(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        numeric_obj: Handle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let mut value = IntlMathematicalValue::new();
        if !Maybe::<IntlMathematicalValue>::v8_To_T_const_14235(
            &IntlMathematicalValue::From(isolate, numeric_obj),
            &raw mut value,
        ) {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        let mut lfmt = Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
            Self::icu_number_formatter(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _lfmt = rt::guard(&raw mut lfmt);
        rt::local!(maybe_formatted, Maybe<FormattedNumber>);
        IntlMathematicalValue::FormatNumeric(
            maybe_formatted,
            isolate,
            Managed_Ptr::<LocalizedNumberFormatter>::raw(&raw mut lfmt),
            &raw const value,
        );
        let _maybe_formatted = rt::guard(maybe_formatted);
        if Maybe::<FormattedNumber>::v8_IsEmpty_const_0dcf9(maybe_formatted) {
            return MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(DirectHandle::<JSArray>::new());
        }
        let mut formatted = rt::room!(FormattedNumber);
        Maybe::<FormattedNumber>::v8_FromJust_9fd11(&raw mut formatted, maybe_formatted);
        let _formatted = rt::guard(&raw mut formatted);
        FormatToJSArray(
            isolate,
            &raw const formatted.base,
            Managed_Ptr::<LocalizedNumberFormatter>::raw(&raw mut lfmt),
            IntlMathematicalValue::IsNaN(&raw const value),
            false,
        )
    }

    // https://tc39.es/ecma262/#sec-number-format-functions

    /// https://tc39.es/ecma402/#sec-formatnumericrange
    pub unsafe fn FormatNumericRange(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        x_obj: Handle<Object>,
        y_obj: Handle<Object>,
    ) -> MaybeDirectHandle<String_> {
        PartitionNumberRangePattern_String__FormatToString(
            isolate,
            number_format,
            x_obj,
            y_obj,
            c"Intl.NumberFormat.prototype.formatRange".as_ptr(),
        )
    }

    /// https://tc39.es/ecma402/#sec-formatnumericrangetoparts
    pub unsafe fn FormatNumericRangeToParts(
        isolate: *mut Isolate,
        number_format: DirectHandle<Self>,
        x_obj: Handle<Object>,
        y_obj: Handle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        PartitionNumberRangePattern_JSArray_FormatRangeToJSArray(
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

impl JSNumberFormat {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        Intl_AvailableLocales::<CheckNumberElements>::Get(LazyInstanceImpl_0828::base_Pointer_3f585(
            JSNumberFormat_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSNumberFormat_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_0828> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNumberFormat {
    pub base: JSObject,
    pub locale_: TaggedMember<String_>,
    pub icu_number_formatter_: TaggedMember<Foreign>,
    pub bound_format_: TaggedMember_Union_JSFunction_Undefined,
}

impl JSNumberFormat {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

/// IntlMathematicalValue is designed only to be used as part of
/// JSNumberFormat and can only be allocate on the stack. We place this class in
/// the header so we can write unit test code for it. Please do NOT use this
/// class outside JSNumberFormat implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlMathematicalValue {
    pub approx_: f64,
    /// Number, BigInt or String
    pub value_: Handle<Object>,
}

impl IntlMathematicalValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { approx_: 0.0, value_: Handle::<Object>::new() } }
}
