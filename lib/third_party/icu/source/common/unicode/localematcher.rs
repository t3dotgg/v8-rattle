// © 2019 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/common/unicode/localematcher.h

use crate::imports::{destroy_7, destroy_8, destroy_9};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR};
use crate::opaque::{LSR, LikelySubtags, LocaleDistance, UHashtable, UVector};

// © 2019 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html

// localematcher.h
// created: 2019may08 Markus W. Scherer

// *
// \file
// \brief C++ API: Locale matcher: User's desired locales vs. application's supported locales.

/// *
/// Builder option for whether the language subtag or the script subtag is most important.
///
/// @see LocaleMatcher::Builder#setFavorSubtag(ULocMatchFavorSubtag)
/// @stable ICU 65
pub type ULocMatchFavorSubtag = u32;
/// *
/// Language differences are most important, then script differences, then region differences.
/// (This is the default behavior.)
///
/// @stable ICU 65
pub const ULOCMATCH_FAVOR_LANGUAGE: ULocMatchFavorSubtag = 0;
/// *
/// Makes script differences matter relatively more than language differences.
///
/// @stable ICU 65
pub const ULOCMATCH_FAVOR_SCRIPT: ULocMatchFavorSubtag = 1;

/// *
/// Builder option for whether all desired locales are treated equally or
/// earlier ones are preferred.
///
/// @see LocaleMatcher::Builder#setDemotionPerDesiredLocale(ULocMatchDemotion)
/// @stable ICU 65
pub type ULocMatchDemotion = u32;
/// *
/// All desired locales are treated equally.
///
/// @stable ICU 65
pub const ULOCMATCH_DEMOTION_NONE: ULocMatchDemotion = 0;
/// *
/// Earlier desired locales are preferred.
///
/// <p>From each desired locale to the next,
/// the distance to any supported locale is increased by an additional amount
/// which is at least as large as most region mismatches.
/// A later desired locale has to have a better match with some supported locale
/// due to more than merely having the same region subtag.
///
/// <p>For example: <code>Supported={en, sv}  desired=[en-GB, sv]</code>
/// yields <code>Result(en-GB, en)</code> because
/// with the demotion of sv its perfect match is no better than
/// the region distance between the earlier desired locale en-GB and en=en-US.
///
/// <p>Notes:
/// <ul>
///  <li>In some cases, language and/or script differences can be as small as
///      the typical region difference. (Example: sr-Latn vs. sr-Cyrl)
///  <li>It is possible for certain region differences to be larger than usual,
///      and larger than the demotion.
///      (As of CLDR 35 there is no such case, but
///       this is possible in future versions of the data.)
/// </ul>
///
/// @stable ICU 65
pub const ULOCMATCH_DEMOTION_REGION: ULocMatchDemotion = 1;

/// *
/// Builder option for whether to include or ignore one-way (fallback) match data.
/// The LocaleMatcher uses CLDR languageMatch data which includes fallback (oneway=true) entries.
/// Sometimes it is desirable to ignore those.
///
/// <p>For example, consider a web application with the UI in a given language,
/// with a link to another, related web app.
/// The link should include the UI language, and the target server may also use
/// the client’s Accept-Language header data.
/// The target server has its own list of supported languages.
/// One may want to favor UI language consistency, that is,
/// if there is a decent match for the original UI language, we want to use it,
/// but not if it is merely a fallback.
///
/// @see LocaleMatcher::Builder#setDirection(ULocMatchDirection)
/// @stable ICU 67
pub type ULocMatchDirection = u32;
/// *
/// Locale matching includes one-way matches such as Breton→French. (default)
///
/// @stable ICU 67
pub const ULOCMATCH_DIRECTION_WITH_ONE_WAY: ULocMatchDirection = 0;
/// *
/// Locale matching limited to two-way matches including e.g. Danish↔Norwegian
/// but ignoring one-way matches.
///
/// @stable ICU 67
pub const ULOCMATCH_DIRECTION_ONLY_TWO_WAY: ULocMatchDirection = 1;

/// *
/// Immutable class that picks the best match between a user's desired locales and
/// an application's supported locales.
/// Movable but not copyable.
///
/// <p>Example:
/// <pre>
/// UErrorCode errorCode = U_ZERO_ERROR;
/// LocaleMatcher matcher = LocaleMatcher::Builder().setSupportedLocales("fr, en-GB, en").build(errorCode);
/// Locale *bestSupported = matcher.getBestLocale(Locale.US, errorCode);  // "en"
/// </pre>
///
/// <p>A matcher takes into account when languages are close to one another,
/// such as Danish and Norwegian,
/// and when regional variants are close, like en-GB and en-AU as opposed to en-US.
///
/// <p>If there are multiple supported locales with the same (language, script, region)
/// likely subtags, then the current implementation returns the first of those locales.
/// It ignores variant subtags (except for pseudolocale variants) and extensions.
/// This may change in future versions.
///
/// <p>For example, the current implementation does not distinguish between
/// de, de-DE, de-Latn, de-1901, de-u-co-phonebk.
///
/// <p>If you prefer one equivalent locale over another, then provide only the preferred one,
/// or place it earlier in the list of supported locales.
///
/// <p>Otherwise, the order of supported locales may have no effect on the best-match results.
/// The current implementation compares each desired locale with supported locales
/// in the following order:
/// 1. Default locale, if supported;
/// 2. CLDR "paradigm locales" like en-GB and es-419;
/// 3. other supported locales.
/// This may change in future versions.
///
/// <p>Often a product will just need one matcher instance, built with the languages
/// that it supports. However, it may want multiple instances with different
/// default languages based on additional information, such as the domain.
///
/// <p>This class is not intended for public subclassing.
///
/// @stable ICU 65
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleMatcher {
    pub likely_subtags: *const LikelySubtags,
    pub locale_distance: *const LocaleDistance,
    pub threshold_distance: i32,
    pub demotion_per_desired_locale: i32,
    pub favor_subtag: ULocMatchFavorSubtag,
    pub direction: ULocMatchDirection,
    /// These are in input order.
    pub supported_locales: *mut *const Locale,
    pub lsrs: *mut LSR,
    pub supported_locales_length: i32,
    /// These are in preference order: 1. Default locale 2. paradigm locales 3. others.
    /// Map<LSR, Integer>
    pub supported_lsr_to_index: *mut UHashtable,
    /// Array versions of the supportedLsrToIndex keys and values.
    /// The distance lookup loops over the supportedLSRs and returns the index of the best match.
    pub supported_lsrs: *mut *const LSR,
    pub supported_indexes: *mut i32,
    pub supported_lsrs_length: i32,
    pub owned_default_locale: *mut Locale,
    pub default_locale: *const Locale,
}

/// *
/// Data for the best-matching pair of a desired and a supported locale.
/// Movable but not copyable.
///
/// @stable ICU 65
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleMatcherResult {
    pub desired_locale: *const Locale,
    pub supported_locale: *const Locale,
    pub desired_index: i32,
    pub supported_index: i32,
    pub desired_is_owned: i8,
}

impl LocaleMatcherResult {
    /// *
    /// Returns the index of the best-matching supported locale in the
    /// constructor’s or builder’s input order (“set” Collection plus “added” locales).
    /// If the matcher was built from a locale list string, then the iteration order is that
    /// of a LocalePriorityList built from the same string.
    /// -1 if the list of supported locales is empty or if none matched well enough.
    ///
    /// @return the index of the best-matching supported locale, or -1.
    /// @stable ICU 65
    #[inline]
    pub unsafe fn get_supported_index(this: *const Self) -> i32 { (*this).supported_index }
}

impl rt::Destroy for LocaleMatcherResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocaleMatcherResult) { destroy_7(this) }
}

/// *
/// LocaleMatcher builder.
/// Movable but not copyable.
///
/// @stable ICU 65
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleMatcherBuilder {
    pub error_code: UErrorCode,
    pub supported_locales: *mut UVector,
    pub threshold_distance: i32,
    pub demotion: ULocMatchDemotion,
    pub default_locale: *mut Locale,
    pub with_default: bool,
    pub favor: ULocMatchFavorSubtag,
    pub direction: ULocMatchDirection,
    pub max_distance_desired: *mut Locale,
    pub max_distance_supported: *mut Locale,
}

impl LocaleMatcherBuilder {
    /// *
    /// Constructs a builder used in chaining parameters for building a LocaleMatcher.
    ///
    /// @return a new Builder object
    /// @stable ICU 65
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            error_code: U_ZERO_ERROR,
            supported_locales: std::ptr::null_mut::<UVector>(),
            threshold_distance: -1,
            demotion: ULOCMATCH_DEMOTION_REGION,
            default_locale: std::ptr::null_mut::<Locale>(),
            with_default: true,
            favor: ULOCMATCH_FAVOR_LANGUAGE,
            direction: ULOCMATCH_DIRECTION_WITH_ONE_WAY,
            max_distance_desired: std::ptr::null_mut::<Locale>(),
            max_distance_supported: std::ptr::null_mut::<Locale>(),
        }
    }
}

impl rt::Destroy for LocaleMatcherBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocaleMatcherBuilder) { destroy_8(this) }
}

impl rt::Destroy for LocaleMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocaleMatcher) { destroy_9(this) }
}
