// © 2017 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/numberformatter.h

use crate::imports::{
    icu_78_ctor_b53b6, icu_78_ctor_d8abf, icu_78_dtor_64fab, icu_78_dtor_b2a7c, impl__dtor_1d460, impl__dtor_b977b,
    number_dtor_32e9e, number_dtor_cb80a,
};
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
pub const kInternalDefaultThreshold: i32 = 3;

/// *
/// A class that defines the notation style to be used when formatting numbers in NumberFormatter.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notation {
    pub fType: Notation_NotationType,
    pub fUnion: Notation_NotationUnion,
}

pub type Notation_NotationType = u32;
impl Notation {
    pub const NTN_SCIENTIFIC: Notation_NotationType = 0;
    pub const NTN_COMPACT: Notation_NotationType = 1;
    pub const NTN_SIMPLE: Notation_NotationType = 2;
    pub const NTN_ERROR: Notation_NotationType = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notation_NotationUnion {
    pub bytes: [u32; 2],
}

impl Notation_NotationUnion {
    /// For NTN_SCIENTIFIC
    /// * @internal (private)
    #[inline(always)]
    pub unsafe fn scientific(&self) -> *mut Notation_NotationUnion_ScientificSettings {
        &raw const self.bytes as *mut Notation_NotationUnion_ScientificSettings
    }

    /// For NTN_COMPACT
    #[inline(always)]
    pub unsafe fn compactStyle(&self) -> *mut UNumberCompactStyle { &raw const self.bytes as *mut UNumberCompactStyle }

    /// For NTN_ERROR
    #[inline(always)]
    pub unsafe fn errorCode(&self) -> *mut UErrorCode { &raw const self.bytes as *mut UErrorCode }
}

/// For NTN_SCIENTIFIC
/// * @internal (private)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notation_NotationUnion_ScientificSettings {
    /// * @internal (private)
    pub fEngineeringInterval: i8,
    /// * @internal (private)
    pub fRequireMinInt: bool,
    /// * @internal (private)
    pub fMinExponentDigits: i16,
    /// * @internal (private)
    pub fExponentSignDisplay: UNumberSignDisplay,
}

impl Notation {
    #[inline]
    pub unsafe fn new() -> Self { Self { fType: Self::NTN_SIMPLE, fUnion: rt::zeroed!(Notation_NotationUnion) } }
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
    pub fType: Precision_PrecisionType,
    pub fUnion: Precision_PrecisionUnion,
    pub fTrailingZeroDisplay: UNumberTrailingZeroDisplay,
}

pub type Precision_PrecisionType = u32;
impl Precision {
    pub const RND_BOGUS: Precision_PrecisionType = 0;
    pub const RND_NONE: Precision_PrecisionType = 1;
    pub const RND_FRACTION: Precision_PrecisionType = 2;
    pub const RND_SIGNIFICANT: Precision_PrecisionType = 3;
    pub const RND_FRACTION_SIGNIFICANT: Precision_PrecisionType = 4;
    /// Used for strange increments like 3.14.
    pub const RND_INCREMENT: Precision_PrecisionType = 5;
    /// Used for increments with 1 as the only digit. This is different than fraction
    /// rounding because it supports having additional trailing zeros. For example, this
    /// class is used to round with the increment 0.010.
    pub const RND_INCREMENT_ONE: Precision_PrecisionType = 6;
    /// Used for increments with 5 as the only digit (nickel rounding).
    pub const RND_INCREMENT_FIVE: Precision_PrecisionType = 7;
    pub const RND_CURRENCY: Precision_PrecisionType = 8;
    pub const RND_ERROR: Precision_PrecisionType = 9;
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Precision_PrecisionUnion {
    /// * @internal (private)
    pub fracSig: Precision_PrecisionUnion_FractionSignificantSettings,
}

impl Precision_PrecisionUnion {
    /// * @internal (private)
    #[inline(always)]
    pub unsafe fn increment(&self) -> *mut Precision_PrecisionUnion_IncrementSettings {
        &raw const self.fracSig as *mut Precision_PrecisionUnion_IncrementSettings
    }

    /// For RND_CURRENCY
    #[inline(always)]
    pub unsafe fn currencyUsage(&self) -> *mut UCurrencyUsage { &raw const self.fracSig as *mut UCurrencyUsage }

    /// For RND_ERROR
    #[inline(always)]
    pub unsafe fn errorCode(&self) -> *mut UErrorCode { &raw const self.fracSig as *mut UErrorCode }
}

/// * @internal (private)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Precision_PrecisionUnion_FractionSignificantSettings {
    /// For RND_FRACTION, RND_SIGNIFICANT, and RND_FRACTION_SIGNIFICANT
    /// * @internal (private)
    pub fMinFrac: i16,
    /// * @internal (private)
    pub fMaxFrac: i16,
    /// * @internal (private)
    pub fMinSig: i16,
    /// * @internal (private)
    pub fMaxSig: i16,
    /// * @internal (private)
    pub fPriority: UNumberRoundingPriority,
    /// *
    /// Whether to retain trailing zeros based on the looser strategy.
    /// @internal (private)
    pub fRetain: bool,
}

/// * @internal (private)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Precision_PrecisionUnion_IncrementSettings {
    /// For RND_INCREMENT, RND_INCREMENT_ONE, and RND_INCREMENT_FIVE
    /// Note: This is a union, so we shouldn't own memory, since
    /// the default destructor would leak it.
    /// * @internal (private)
    pub fIncrement: usize,
    /// * @internal (private)
    pub fIncrementMagnitude: i16,
    /// * @internal (private)
    pub fMinFrac: i16,
}

impl Precision {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            fType: Self::RND_BOGUS,
            fUnion: rt::room!(Precision_PrecisionUnion),
            fTrailingZeroDisplay: UNUM_TRAILING_ZERO_AUTO,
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
    pub fUnion: IntegerWidth_Union,
    pub fHasError: bool,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct IntegerWidth_Union {
    pub minMaxInt: IntegerWidth_Union_Struct,
}

impl IntegerWidth_Union {
    #[inline(always)]
    pub unsafe fn errorCode(&self) -> *mut UErrorCode { &raw const self.minMaxInt as *mut UErrorCode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerWidth_Union_Struct {
    pub fMinInt: i16,
    pub fMaxInt: i16,
    pub fFormatFailIfMoreThanMaxDigits: bool,
}

impl IntegerWidth {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { fUnion: rt::room!(IntegerWidth_Union), fHasError: false };
        // NOLINT
        this.fUnion.minMaxInt.fMinInt = -1;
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
    pub fMagnitude: i32,
    pub fArbitrary: *mut DecNum,
    pub fError: UErrorCode,
}

impl rt::Destroy for Scale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scale) { number_dtor_32e9e(this) }
}

impl Scale {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { fMagnitude: 0, fArbitrary: std::ptr::null_mut::<DecNum>(), fError: U_ZERO_ERROR }
    }
}

/// Do not enclose entire StringProp with #ifndef U_HIDE_INTERNAL_API, needed for a protected field.
/// And do not enclose its class boilerplate within #ifndef U_HIDE_INTERNAL_API.
/// *
/// Manages NumberFormatterSettings::usage()'s char* instance on the heap.
/// @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringProp {
    pub fValue: *mut i8,
    pub fLength: i16,
    pub fError: UErrorCode,
}

impl StringProp {
    #[inline]
    pub unsafe fn new() -> Self { Self { fValue: std::ptr::null_mut::<i8>(), fLength: 0, fError: U_ZERO_ERROR } }
}

/// Do not enclose entire SymbolsWrapper with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsWrapper {
    pub fType: SymbolsWrapper_SymbolsPointerType,
    pub fPtr: SymbolsWrapper_Union,
}

impl SymbolsWrapper {
    /// * @internal
    #[inline]
    pub unsafe fn new() -> Self {
        Self { fType: Self::SYMPTR_NONE, fPtr: SymbolsWrapper_Union { dfs: std::ptr::null::<DecimalFormatSymbols>() } }
    }
}

pub type SymbolsWrapper_SymbolsPointerType = u32;
impl SymbolsWrapper {
    pub const SYMPTR_NONE: SymbolsWrapper_SymbolsPointerType = 0;
    pub const SYMPTR_DFS: SymbolsWrapper_SymbolsPointerType = 1;
    pub const SYMPTR_NS: SymbolsWrapper_SymbolsPointerType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsWrapper_Union {
    pub dfs: *const DecimalFormatSymbols,
}

impl SymbolsWrapper_Union {
    #[inline(always)]
    pub unsafe fn ns(&self) -> *mut *const NumberingSystem { &raw const self.dfs as *mut *const NumberingSystem }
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
    pub fGrouping1: i16,
    pub fGrouping2: i16,
    /// *
    /// The minimum grouping size, with the following special values:
    /// <ul>
    /// <li>-2 = needs locale data
    /// <li>-3 = no less than 2
    /// </ul>
    pub fMinGrouping: i16,
    /// *
    /// The UNumberGroupingStrategy that was used to create this Grouper, or UNUM_GROUPING_COUNT if this
    /// was not created from a UNumberGroupingStrategy.
    pub fStrategy: UNumberGroupingStrategy,
}

impl Grouper {
    #[inline]
    pub unsafe fn new() -> Self { Self { fGrouping1: -3, fGrouping2: 0, fMinGrouping: 0, fStrategy: 0 } }
}

/// Do not enclose entire Padder with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Padder {
    /// -3 = error; -2 = bogus; -1 = no padding
    pub fWidth: i32,
    pub fUnion: Padder_Union,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Padder_Union {
    pub padding: Padder_Union_Struct,
}

impl Padder_Union {
    #[inline(always)]
    pub unsafe fn errorCode(&self) -> *mut UErrorCode { &raw const self.padding as *mut UErrorCode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Padder_Union_Struct {
    pub fCp: i32,
    pub fPosition: UNumberFormatPadPosition,
}

impl Padder {
    /// NOLINT
    #[inline]
    pub unsafe fn new() -> Self { Self { fWidth: -2, fUnion: rt::room!(Padder_Union) } }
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
    pub perUnit: MeasureUnit,
    /// * @internal
    /// = Precision();  (bogus)
    pub precision: Precision,
    /// * @internal
    pub roundingMode: UNumberFormatRoundingMode,
    /// * @internal
    /// = Grouper();  (bogus)
    pub grouper: Grouper,
    /// * @internal
    /// = Padder();   (bogus)
    pub padder: Padder,
    /// * @internal
    /// = IntegerWidth(); (bogus)
    pub integerWidth: IntegerWidth,
    /// * @internal
    pub symbols: SymbolsWrapper,
    // UNUM_XYZ_COUNT denotes null (bogus) values.
    /// * @internal
    pub unitWidth: UNumberUnitWidth,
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
    pub unitDisplayCase: StringProp,
    /// * @internal
    /// no ownership
    pub affixProvider: *const AffixPatternProvider,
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
    pub unsafe fn ctor(this: *mut Self) {
        (*this).notation = Notation::new();
        icu_78_ctor_b53b6(&raw mut (*this).unit);
        icu_78_ctor_b53b6(&raw mut (*this).perUnit);
        (*this).precision = Precision::new();
        (*this).roundingMode = UNUM_ROUND_HALFEVEN;
        (*this).grouper = Grouper::new();
        (*this).padder = Padder::new();
        (*this).integerWidth = IntegerWidth::new();
        (*this).symbols = SymbolsWrapper::new();
        (*this).unitWidth = UNUM_UNIT_WIDTH_COUNT;
        (*this).sign = UNUM_SIGN_COUNT;
        (*this).approximately = false;
        (*this).decimal = UNUM_DECIMAL_SEPARATOR_COUNT;
        (*this).scale = Scale::new();
        (*this).usage = StringProp::new();
        (*this).unitDisplayCase = StringProp::new();
        (*this).affixProvider = std::ptr::null::<AffixPatternProvider>();
        (*this).rules = std::ptr::null::<PluralRules>();
        (*this).threshold = kInternalDefaultThreshold;
        icu_78_ctor_d8abf(&raw mut (*this).locale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        icu_78_dtor_64fab(&raw mut (*this).locale);
        impl__dtor_1d460(&raw mut (*this).unitDisplayCase);
        impl__dtor_1d460(&raw mut (*this).usage);
        number_dtor_32e9e(&raw mut (*this).scale);
        impl__dtor_b977b(&raw mut (*this).symbols);
        icu_78_dtor_b2a7c(&raw mut (*this).perUnit);
        icu_78_dtor_b2a7c(&raw mut (*this).unit);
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
    pub fMacros: MacroProps,
    pub _of: std::marker::PhantomData<Derived>,
}

impl NumberFormatterSettings<UnlocalizedNumberFormatter> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MacroProps::dtor(&raw mut (*this).fMacros); }

    /// Don't construct me directly!  Use (Un)LocalizedNumberFormatter.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { MacroProps::ctor(&raw mut (*this).fMacros); }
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

impl rt::Destroy for UnlocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnlocalizedNumberFormatter) { UnlocalizedNumberFormatter::dtor(this) }
}

impl UnlocalizedNumberFormatter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NumberFormatterSettings::<Self>::dtor(this as *mut NumberFormatterSettings<Self>);
    }

    /// *
    /// Default constructor: puts the formatter into a valid but undefined state.
    ///
    /// @stable ICU 62
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NumberFormatterSettings::<Self>::ctor(this as *mut NumberFormatterSettings<Self>);
    }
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
    pub fCompiled: *const NumberFormatterImpl,
    /// internally cast to u_atomic_int32_t
    pub fUnsafeCallCount: [i8; 8],
    /// Owned pointer to a DecimalFormatWarehouse, used when copying a LocalizedNumberFormatter
    /// from a DecimalFormat.
    pub fWarehouse: *const DecimalFormatWarehouse,
}

impl rt::Destroy for LocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalizedNumberFormatter) { number_dtor_cb80a(this) }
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
