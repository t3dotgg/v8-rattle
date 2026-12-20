// © 2017 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/numberformatter.h

use crate::imports::{construct_3, construct_8, destroy_10, destroy_24, destroy_25, destroy_26, destroy_27, destroy_28};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::ucurr::UCurrencyUsage;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::dcfmtsym::DecimalFormatSymbols;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numsys::NumberingSystem;
use crate::lib::third_party::icu::source::i18n::unicode::plurrule::PluralRules;
use crate::lib::third_party::icu::source::i18n::unicode::unum::{UNumberCompactStyle, UNumberFormatPadPosition};
use crate::lib::third_party::icu::source::i18n::unicode::unumberformatter::{
    UNUM_DECIMAL_SEPARATOR_COUNT, UNUM_SIGN_COUNT, UNUM_TRAILING_ZERO_AUTO, UNUM_UNIT_WIDTH_COUNT,
    UNumberDecimalSeparatorDisplay, UNumberRoundingPriority, UNumberSignDisplay, UNumberTrailingZeroDisplay,
    UNumberUnitWidth,
};
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::{
    UNUM_ROUND_HALFEVEN, UNumberFormatRoundingMode, UNumberGroupingStrategy,
};
use crate::opaque::{AffixPatternProvider, DecNum, DecimalFormatWarehouse, NumberFormatterImpl};

/// can't be #ifndef U_HIDE_INTERNAL_API; needed for struct initialization
/// *
/// Use a default threshold of 3. This means that the third time .format() is called, the data structures get built
/// using the "safe" code path. The first two calls to .format() will trigger the unsafe code path.
///
/// @internal
pub const INTERNAL_DEFAULT_THRESHOLD: i32 = 3;

/// *
/// A class that defines the notation style to be used when formatting numbers in NumberFormatter.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notation {
    pub f_type: NotationType,
    pub f_union: NotationUnion,
}

pub type NotationType = u32;
impl Notation {
    pub const NTN_SCIENTIFIC: NotationType = 0;
    pub const NTN_COMPACT: NotationType = 1;
    pub const NTN_SIMPLE: NotationType = 2;
    pub const NTN_ERROR: NotationType = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotationUnion {
    pub bytes: [u32; 2],
}

impl NotationUnion {
    /// For NTN_SCIENTIFIC
    /// * @internal (private)
    #[inline(always)]
    pub unsafe fn scientific(&self) -> *mut ScientificSettings { &raw const self.bytes as *mut ScientificSettings }

    /// For NTN_COMPACT
    #[inline(always)]
    pub unsafe fn compact_style(&self) -> *mut UNumberCompactStyle { &raw const self.bytes as *mut UNumberCompactStyle }

    /// For NTN_ERROR
    #[inline(always)]
    pub unsafe fn error_code(&self) -> *mut UErrorCode { &raw const self.bytes as *mut UErrorCode }
}

/// For NTN_SCIENTIFIC
/// * @internal (private)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScientificSettings {
    /// * @internal (private)
    pub f_engineering_interval: i8,
    /// * @internal (private)
    pub f_require_min_int: bool,
    /// * @internal (private)
    pub f_min_exponent_digits: i16,
    /// * @internal (private)
    pub f_exponent_sign_display: UNumberSignDisplay,
}

impl Notation {
    #[inline]
    pub unsafe fn new() -> Self { Self { f_type: Self::NTN_SIMPLE, f_union: rt::zeroed!(NotationUnion) } }
}

/// *
/// A class that defines the scientific notation style to be used when formatting numbers in NumberFormatter.
///
/// <p>
/// To create a ScientificNotation, use one of the factory methods in {@link Notation}.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScientificNotation {
    pub base: Notation,
}

/// *
/// A class that defines the rounding precision to be used when formatting numbers in NumberFormatter.
///
/// <p>
/// To create a Precision, use one of the factory methods.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Precision {
    pub f_type: PrecisionType,
    pub f_union: PrecisionUnion,
    pub f_trailing_zero_display: UNumberTrailingZeroDisplay,
}

pub type PrecisionType = u32;
impl Precision {
    pub const RND_BOGUS: PrecisionType = 0;
    pub const RND_NONE: PrecisionType = 1;
    pub const RND_FRACTION: PrecisionType = 2;
    pub const RND_SIGNIFICANT: PrecisionType = 3;
    pub const RND_FRACTION_SIGNIFICANT: PrecisionType = 4;
    /// Used for strange increments like 3.14.
    pub const RND_INCREMENT: PrecisionType = 5;
    /// Used for increments with 1 as the only digit. This is different than fraction
    /// rounding because it supports having additional trailing zeros. For example, this
    /// class is used to round with the increment 0.010.
    pub const RND_INCREMENT_ONE: PrecisionType = 6;
    /// Used for increments with 5 as the only digit (nickel rounding).
    pub const RND_INCREMENT_FIVE: PrecisionType = 7;
    pub const RND_CURRENCY: PrecisionType = 8;
    pub const RND_ERROR: PrecisionType = 9;
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct PrecisionUnion {
    /// * @internal (private)
    pub frac_sig: FractionSignificantSettings,
}

impl PrecisionUnion {
    /// * @internal (private)
    #[inline(always)]
    pub unsafe fn increment(&self) -> *mut IncrementSettings { &raw const self.frac_sig as *mut IncrementSettings }

    /// For RND_CURRENCY
    #[inline(always)]
    pub unsafe fn currency_usage(&self) -> *mut UCurrencyUsage { &raw const self.frac_sig as *mut UCurrencyUsage }

    /// For RND_ERROR
    #[inline(always)]
    pub unsafe fn error_code(&self) -> *mut UErrorCode { &raw const self.frac_sig as *mut UErrorCode }
}

/// * @internal (private)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FractionSignificantSettings {
    /// For RND_FRACTION, RND_SIGNIFICANT, and RND_FRACTION_SIGNIFICANT
    /// * @internal (private)
    pub f_min_frac: i16,
    /// * @internal (private)
    pub f_max_frac: i16,
    /// * @internal (private)
    pub f_min_sig: i16,
    /// * @internal (private)
    pub f_max_sig: i16,
    /// * @internal (private)
    pub f_priority: UNumberRoundingPriority,
    /// *
    /// Whether to retain trailing zeros based on the looser strategy.
    /// @internal (private)
    pub f_retain: bool,
}

/// * @internal (private)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementSettings {
    /// For RND_INCREMENT, RND_INCREMENT_ONE, and RND_INCREMENT_FIVE
    /// Note: This is a union, so we shouldn't own memory, since
    /// the default destructor would leak it.
    /// * @internal (private)
    pub f_increment: usize,
    /// * @internal (private)
    pub f_increment_magnitude: i16,
    /// * @internal (private)
    pub f_min_frac: i16,
}

impl Precision {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            f_type: Self::RND_BOGUS,
            f_union: rt::room!(PrecisionUnion),
            f_trailing_zero_display: UNUM_TRAILING_ZERO_AUTO,
        }
    }
}

/// *
/// A class that defines a rounding precision based on a number of fraction places and optionally significant digits to be
/// used when formatting numbers in NumberFormatter.
///
/// <p>
/// To create a FractionPrecision, use one of the factory methods on Precision.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FractionPrecision {
    pub base: Precision,
}

/// *
/// A class that defines a rounding precision parameterized by a rounding increment to be used when formatting numbers in
/// NumberFormatter.
///
/// <p>
/// To create an IncrementPrecision, use one of the factory methods on Precision.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementPrecision {
    pub base: Precision,
}

/// *
/// A class that defines the strategy for padding and truncating integers before the decimal separator.
///
/// <p>
/// To create an IntegerWidth, use one of the factory methods.
///
/// @stable ICU 60
/// @see NumberFormatter
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerWidth {
    pub f_union: IntegerWidthUnion,
    pub f_has_error: bool,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct IntegerWidthUnion {
    pub min_max_int: IntegerWidthUnionStruct,
}

impl IntegerWidthUnion {
    #[inline(always)]
    pub unsafe fn error_code(&self) -> *mut UErrorCode { &raw const self.min_max_int as *mut UErrorCode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerWidthUnionStruct {
    pub f_min_int: i16,
    pub f_max_int: i16,
    pub f_format_fail_if_more_than_max_digits: bool,
}

impl IntegerWidth {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { f_union: rt::room!(IntegerWidthUnion), f_has_error: false };
        // NOLINT
        this.f_union.min_max_int.f_min_int = -1;
        this
    }
}

/// *
/// A class that defines a quantity by which a number should be multiplied when formatting.
///
/// <p>
/// To create a Scale, use one of the factory methods.
///
/// @stable ICU 62
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scale {
    pub f_magnitude: i32,
    pub f_arbitrary: *mut DecNum,
    pub f_error: UErrorCode,
}

impl Scale {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { f_magnitude: 0, f_arbitrary: std::ptr::null_mut::<DecNum>(), f_error: U_ZERO_ERROR }
    }
}

impl rt::Destroy for Scale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scale) { destroy_25(this) }
}

/// Do not enclose entire StringProp with #ifndef U_HIDE_INTERNAL_API, needed for a protected field.
/// And do not enclose its class boilerplate within #ifndef U_HIDE_INTERNAL_API.
/// *
/// Manages NumberFormatterSettings::usage()'s char* instance on the heap.
/// @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringProp {
    pub f_value: *mut i8,
    pub f_length: i16,
    pub f_error: UErrorCode,
}

impl StringProp {
    #[inline]
    pub unsafe fn new() -> Self { Self { f_value: std::ptr::null_mut::<i8>(), f_length: 0, f_error: U_ZERO_ERROR } }
}

/// Do not enclose entire SymbolsWrapper with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsWrapper {
    pub f_type: SymbolsPointerType,
    pub f_ptr: SymbolsWrapperUnion,
}

pub type SymbolsPointerType = u32;
impl SymbolsWrapper {
    pub const SYMPTR_NONE: SymbolsPointerType = 0;
    pub const SYMPTR_DFS: SymbolsPointerType = 1;
    pub const SYMPTR_NS: SymbolsPointerType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsWrapperUnion {
    pub dfs: *const DecimalFormatSymbols,
}

impl SymbolsWrapperUnion {
    #[inline(always)]
    pub unsafe fn ns(&self) -> *mut *const NumberingSystem { &raw const self.dfs as *mut *const NumberingSystem }
}

impl SymbolsWrapper {
    /// * @internal
    #[inline]
    pub unsafe fn new() -> Self {
        Self { f_type: Self::SYMPTR_NONE, f_ptr: SymbolsWrapperUnion { dfs: std::ptr::null::<DecimalFormatSymbols>() } }
    }
}

/// Do not enclose entire Grouper with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Grouper {
    /// *
    /// The grouping sizes, with the following special values:
    /// <ul>
    /// <li>-1 = no grouping
    /// <li>-2 = needs locale data
    /// <li>-4 = fall back to Western grouping if not in locale
    /// </ul>
    pub f_grouping1: i16,
    pub f_grouping2: i16,
    /// *
    /// The minimum grouping size, with the following special values:
    /// <ul>
    /// <li>-2 = needs locale data
    /// <li>-3 = no less than 2
    /// </ul>
    pub f_min_grouping: i16,
    /// *
    /// The UNumberGroupingStrategy that was used to create this Grouper, or UNUM_GROUPING_COUNT if this
    /// was not created from a UNumberGroupingStrategy.
    pub f_strategy: UNumberGroupingStrategy,
}

impl Grouper {
    #[inline]
    pub unsafe fn new() -> Self { Self { f_grouping1: -3, f_grouping2: 0, f_min_grouping: 0, f_strategy: 0 } }
}

/// Do not enclose entire Padder with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Padder {
    /// -3 = error; -2 = bogus; -1 = no padding
    pub f_width: i32,
    pub f_union: PadderUnion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PadderUnion {
    pub padding: PadderUnionStruct,
}

impl PadderUnion {
    #[inline(always)]
    pub unsafe fn error_code(&self) -> *mut UErrorCode { &raw const self.padding as *mut UErrorCode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PadderUnionStruct {
    pub f_cp: i32,
    pub f_position: UNumberFormatPadPosition,
}

impl Padder {
    /// NOLINT
    #[inline]
    pub unsafe fn new() -> Self { Self { f_width: -2, f_union: rt::room!(PadderUnion) } }
}

/// Do not enclose entire MacroProps with #ifndef U_HIDE_INTERNAL_API, needed for a protected field.
/// U_I18N_API because intltest uses it.
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroProps {
    pub _empty: [u8; 4],
    /// * @internal
    pub notation: Notation,
    /// * @internal
    /// = MeasureUnit();  (the base dimensionless unit)
    pub unit: MeasureUnit,
    /// * @internal
    /// = MeasureUnit();  (the base dimensionless unit)
    pub per_unit: MeasureUnit,
    /// * @internal
    /// = Precision();  (bogus)
    pub precision: Precision,
    /// * @internal
    pub rounding_mode: UNumberFormatRoundingMode,
    /// * @internal
    /// = Grouper();  (bogus)
    pub grouper: Grouper,
    /// * @internal
    /// = Padder();   (bogus)
    pub padder: Padder,
    /// * @internal
    /// = IntegerWidth(); (bogus)
    pub integer_width: IntegerWidth,
    /// * @internal
    pub symbols: SymbolsWrapper,
    // UNUM_XYZ_COUNT denotes null (bogus) values.
    /// * @internal
    pub unit_width: UNumberUnitWidth,
    /// * @internal
    pub sign: UNumberSignDisplay,
    /// * @internal
    pub approximately: bool,
    /// * @internal
    pub decimal: UNumberDecimalSeparatorDisplay,
    /// * @internal
    /// = Scale();  (benign value)
    pub scale: Scale,
    /// * @internal
    /// = StringProp();  (no usage)
    pub usage: StringProp,
    /// * @internal
    /// = StringProp();  (nominative)
    pub unit_display_case: StringProp,
    /// * @internal
    /// no ownership
    pub affix_provider: *const AffixPatternProvider,
    /// * @internal
    /// no ownership
    pub rules: *const PluralRules,
    /// * @internal
    pub threshold: i32,
    /// * @internal
    pub locale: Locale,
}

impl MacroProps {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).notation = Notation::new();
        construct_8(&raw mut (*this).unit);
        construct_8(&raw mut (*this).per_unit);
        (*this).precision = Precision::new();
        (*this).rounding_mode = UNUM_ROUND_HALFEVEN;
        (*this).grouper = Grouper::new();
        (*this).padder = Padder::new();
        (*this).integer_width = IntegerWidth::new();
        (*this).symbols = SymbolsWrapper::new();
        (*this).unit_width = UNUM_UNIT_WIDTH_COUNT;
        (*this).sign = UNUM_SIGN_COUNT;
        (*this).approximately = false;
        (*this).decimal = UNUM_DECIMAL_SEPARATOR_COUNT;
        (*this).scale = Scale::new();
        (*this).usage = StringProp::new();
        (*this).unit_display_case = StringProp::new();
        (*this).affix_provider = std::ptr::null::<AffixPatternProvider>();
        (*this).rules = std::ptr::null::<PluralRules>();
        (*this).threshold = INTERNAL_DEFAULT_THRESHOLD;
        construct_3(&raw mut (*this).locale);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        destroy_10(&raw mut (*this).locale);
        destroy_26(&raw mut (*this).unit_display_case);
        destroy_26(&raw mut (*this).usage);
        destroy_25(&raw mut (*this).scale);
        destroy_27(&raw mut (*this).symbols);
        destroy_24(&raw mut (*this).per_unit);
        destroy_24(&raw mut (*this).unit);
    }
}

// Ignore MSVC warning 4661. This is generated for NumberFormatterSettings<>::toSkeleton() as this method
// is defined elsewhere (in number_skeletons.cpp). The compiler is warning that the explicit template instantiation
// inside this single translation unit (CPP file) is incomplete, and thus it isn't sure if the template class is
// fully defined. However, since each translation unit explicitly instantiates all the necessary template classes,
// they will all be passed to the linker, and the linker will still find and export all the class members.

/// *
/// An abstract base class for specifying settings related to number formatting. This class is implemented by
/// {@link UnlocalizedNumberFormatter} and {@link LocalizedNumberFormatter}. This class is not intended for
/// public subclassing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormatterSettings<Derived> {
    // NOTE: Uses default copy and move constructors.
    pub f_macros: MacroProps,
    pub _of: std::marker::PhantomData<Derived>,
}

impl NumberFormatterSettings<UnlocalizedNumberFormatter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MacroProps::destroy(&raw mut (*this).f_macros); }

    /// Don't construct me directly!  Use (Un)LocalizedNumberFormatter.
    #[inline]
    pub unsafe fn construct(this: *mut Self) { MacroProps::construct(&raw mut (*this).f_macros); }
}

/// *
/// A NumberFormatter that does not yet have a locale. In order to format numbers, a locale must be specified.
///
/// Instances of this class are immutable and thread-safe.
///
/// @see NumberFormatter
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlocalizedNumberFormatter {
    pub base: NumberFormatterSettings<UnlocalizedNumberFormatter>,
    pub pad_288: [u8; 8],
}

impl UnlocalizedNumberFormatter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NumberFormatterSettings::<Self>::destroy(this as *mut NumberFormatterSettings<Self>);
    }

    /// *
    /// Default constructor: puts the formatter into a valid but undefined state.
    ///
    /// @stable ICU 62
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NumberFormatterSettings::<Self>::construct(this as *mut NumberFormatterSettings<Self>);
    }
}

impl rt::Destroy for UnlocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnlocalizedNumberFormatter) { UnlocalizedNumberFormatter::destroy(this) }
}

/// *
/// A NumberFormatter that has a locale associated with it; this means .format() methods are available.
///
/// Instances of this class are immutable and thread-safe.
///
/// @see NumberFormatter
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalizedNumberFormatter {
    pub base: NumberFormatterSettings<LocalizedNumberFormatter>,
    /// Note: fCompiled can't be a LocalPointer because impl::NumberFormatterImpl is defined in an internal
    /// header, and LocalPointer needs the full class definition in order to delete the instance.
    pub f_compiled: *const NumberFormatterImpl,
    /// internally cast to u_atomic_int32_t
    pub f_unsafe_call_count: [i8; 8],
    /// Owned pointer to a DecimalFormatWarehouse, used when copying a LocalizedNumberFormatter
    /// from a DecimalFormat.
    pub f_warehouse: *const DecimalFormatWarehouse,
}

impl rt::Destroy for LocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalizedNumberFormatter) { destroy_28(this) }
}

// Warning 4661.

/// *
/// See the main description in numberformatter.h for documentation and examples.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormatter {
    pub _empty: u8,
}
