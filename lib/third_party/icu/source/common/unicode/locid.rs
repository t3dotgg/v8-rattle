// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 1996-2015, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// *****************************************************************************
//
// File locid.h
//
// Created by: Helena Shih
//
// Modification History:
//
//   Date        Name        Description
//   02/11/97    aliu        Changed gLocPath to fgLocPath and added methods to
//                           get and set it.
//   04/02/97    aliu        Made operator!= inline; fixed return value of getName().
//   04/15/97    aliu        Cleanup for AIX/Win32.
//   04/24/97    aliu        Numerous changes per code review.
//   08/18/98    stephen     Added tokenizeString(),changed getDisplayName()
//   09/08/98    stephen     Moved definition of kEmptyString for Mac Port
//   11/09/99    weiv        Added const char * getName() const;
//   04/12/00    srl         removing unicodestring api's and cached hash code
//   08/10/01    grhoten     Change the static Locales to accessor functions
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/locid.h

use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::opaque::Locale_Heap_Alloc;
#[cfg(feature = "v8")]
use crate::imports::{Locale_Iterator__VTABLE, icu_78_dtor_64fab, op_eq};

/// *
/// A <code>Locale</code> object represents a specific geographical, political,
/// or cultural region. An operation that requires a <code>Locale</code> to perform
/// its task is called <em>locale-sensitive</em> and uses the <code>Locale</code>
/// to tailor information for the user. For example, displaying a number
/// is a locale-sensitive operation--the number should be formatted
/// according to the customs/conventions of the user's native country,
/// region, or culture.
///
/// The Locale class is not suitable for subclassing.
///
/// <P>
/// You can create a <code>Locale</code> object using the constructor in
/// this class:
/// \htmlonly<blockquote>\endhtmlonly
/// <pre>
///      Locale( const   char*  language,
///              const   char*  country,
///              const   char*  variant);
/// </pre>
/// \htmlonly</blockquote>\endhtmlonly
/// The first argument to the constructors is a valid <STRONG>ISO
/// Language Code.</STRONG> These codes are the lower-case two-letter
/// codes as defined by ISO-639.
/// You can find a full list of these codes at:
/// <BR><a href ="http://www.loc.gov/standards/iso639-2/">
/// http://www.loc.gov/standards/iso639-2/</a>
///
/// <P>
/// The second argument to the constructors is a valid <STRONG>ISO Country
/// Code.</STRONG> These codes are the upper-case two-letter codes
/// as defined by ISO-3166.
/// You can find a full list of these codes at a number of sites, such as:
/// <BR><a href="http://www.iso.org/iso/en/prods-services/iso3166ma/index.html">
/// http://www.iso.org/iso/en/prods-services/iso3166ma/index.html</a>
///
/// <P>
/// The third constructor requires a third argument--the <STRONG>Variant.</STRONG>
/// The Variant codes are vendor and browser-specific.
/// For example, use REVISED for a language's revised script orthography, and POSIX for POSIX.
/// Where there are two variants, separate them with an underscore, and
/// put the most important one first. For
/// example, a Traditional Spanish collation might be referenced, with
/// "ES", "ES", "Traditional_POSIX".
///
/// <P>
/// Because a <code>Locale</code> object is just an identifier for a region,
/// no validity check is performed when you construct a <code>Locale</code>.
/// If you want to see whether particular resources are available for the
/// <code>Locale</code> you construct, you must query those resources. For
/// example, ask the <code>NumberFormat</code> for the locales it supports
/// using its <code>getAvailableLocales</code> method.
/// <BR><STRONG>Note:</STRONG> When you ask for a resource for a particular
/// locale, you get back the best available match, not necessarily
/// precisely what you asked for. For more information, look at
/// <code>ResourceBundle</code>.
///
/// <P>
/// The <code>Locale</code> class provides a number of convenient constants
/// that you can use to create <code>Locale</code> objects for commonly used
/// locales. For example, the following refers to a <code>Locale</code> object
/// for the United States:
/// \htmlonly<blockquote>\endhtmlonly
/// <pre>
///      Locale::getUS()
/// </pre>
/// \htmlonly</blockquote>\endhtmlonly
///
/// <P>
/// Once you've created a <code>Locale</code> you can query it for information about
/// itself. Use <code>getCountry</code> to get the ISO Country Code and
/// <code>getLanguage</code> to get the ISO Language Code. You can
/// use <code>getDisplayCountry</code> to get the
/// name of the country suitable for displaying to the user. Similarly,
/// you can use <code>getDisplayLanguage</code> to get the name of
/// the language suitable for displaying to the user. Interestingly,
/// the <code>getDisplayXXX</code> methods are themselves locale-sensitive
/// and have two versions: one that uses the default locale and one
/// that takes a locale as an argument and displays the name or country in
/// a language appropriate to that locale.
///
/// <P>
/// ICU provides a number of classes that perform locale-sensitive
/// operations. For example, the <code>NumberFormat</code> class formats
/// numbers, currency, or percentages in a locale-sensitive manner. Classes
/// such as <code>NumberFormat</code> have a number of convenience methods
/// for creating a default object of that type. For example, the
/// <code>NumberFormat</code> class provides these three convenience methods
/// for creating a default <code>NumberFormat</code> object:
/// \htmlonly<blockquote>\endhtmlonly
/// <pre>
///    UErrorCode success = U_ZERO_ERROR;
///    Locale myLocale;
///    NumberFormat *nf;
///
///    nf = NumberFormat::createInstance( success );          delete nf;
///    nf = NumberFormat::createCurrencyInstance( success );  delete nf;
///    nf = NumberFormat::createPercentInstance( success );   delete nf;
/// </pre>
/// \htmlonly</blockquote>\endhtmlonly
/// Each of these methods has two variants; one with an explicit locale
/// and one without; the latter using the default locale.
/// \htmlonly<blockquote>\endhtmlonly
/// <pre>
///    nf = NumberFormat::createInstance( myLocale, success );          delete nf;
///    nf = NumberFormat::createCurrencyInstance( myLocale, success );  delete nf;
///    nf = NumberFormat::createPercentInstance( myLocale, success );   delete nf;
/// </pre>
/// \htmlonly</blockquote>\endhtmlonly
/// A <code>Locale</code> is the mechanism for identifying the kind of object
/// (<code>NumberFormat</code>) that you would like to get. The locale is
/// <STRONG>just</STRONG> a mechanism for identifying objects,
/// <STRONG>not</STRONG> a container for the objects themselves.
///
/// <P>
/// Each class that performs locale-sensitive operations allows you
/// to get all the available objects of that type. You can sift
/// through these objects by language, country, or variant,
/// and use the display names to present a menu to the user.
/// For example, you can create a menu of all the collation objects
/// suitable for a given language. Such classes implement these
/// three class methods:
/// \htmlonly<blockquote>\endhtmlonly
/// <pre>
///      static Locale* getAvailableLocales(int32_t& numLocales)
///      static UnicodeString& getDisplayName(const Locale&  objectLocale,
///                                           const Locale&  displayLocale,
///                                           UnicodeString& displayName)
///      static UnicodeString& getDisplayName(const Locale&  objectLocale,
///                                           UnicodeString& displayName)
/// </pre>
/// \htmlonly</blockquote>\endhtmlonly
///
/// @stable ICU 2.0
/// @see ResourceBundle
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Locale {
    pub base: UObject,
    /// *
    /// This is kind of std::variant but customized to not waste any space on the
    /// discriminator or on any padding, and to copy any heap allocated object.
    pub payload: Locale_Payload,
}
const _: () = assert!(size_of::<Locale_Nest>() == Locale_Nest::SIZE);
const _: () = assert!(size_of::<Locale_Heap>() <= size_of::<Locale_Nest>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Locale_vtable {
    pub destroy: unsafe extern "C" fn(*mut Locale),
    pub delete: unsafe extern "C" fn(*mut Locale),
    pub getDynamicClassID: unsafe extern "C" fn(*const Locale) -> *mut rt::c_void,
}

#[cfg(feature = "v8")]
impl rt::Destroy for Locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Locale) { icu_78_dtor_64fab(this) }
}

/// *
/// A Locale iterator interface similar to a Java Iterator<Locale>.
/// @stable ICU 65
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Locale_Iterator_ {
    pub vptr: *const rt::Table,
}

impl Locale_Iterator_ {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: (Locale_Iterator__VTABLE.p() as *const usize).add(2) as *const rt::Table }
    }
}

/// Internal constructor to allow construction of a locale object with
///  NO side effects.   (Default constructor tries to get
///  the default locale.)
pub type Locale_ELocaleType = u8;
impl Locale {
    pub const eBOGUS: Locale_ELocaleType = 0;
    pub const eNEST: Locale_ELocaleType = 1;
    pub const eHEAP: Locale_ELocaleType = 2;
}

/// *
/// Locale data that can be nested directly within the union Payload object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Locale_Nest {
    pub type_: Locale_ELocaleType,
    pub language: [i8; 4],
    pub script: [i8; 5],
    pub region: [i8; 4],
    pub variantBegin: u8,
    pub baseName: [i8; Locale_Nest::SIZE
        - size_of::<Locale_ELocaleType>()
        - size_of::<[i8; 4]>()
        - size_of::<[i8; 5]>()
        - size_of::<[i8; 4]>()
        - size_of::<u8>()],
}

impl Locale_Nest {
    pub const SIZE: usize = 32;
}

/// *
/// Locale data that needs to be heap allocated in the union Payload object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Locale_Heap {
    pub type_: Locale_ELocaleType,
    pub language: [i8; 12],
    pub script: [i8; 6],
    pub region: [i8; 4],
    pub ptr: *mut Locale_Heap_Alloc,
}

/// *
/// This is kind of std::variant but customized to not waste any space on the
/// discriminator or on any padding, and to copy any heap allocated object.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Locale_Payload {
    pub nest: Locale_Nest,
}

impl Locale_Payload {
    #[inline(always)]
    pub unsafe fn heap(&self) -> *mut Locale_Heap { &raw const self.nest as *mut Locale_Heap }

    #[inline(always)]
    pub unsafe fn type_(&self) -> *mut Locale_ELocaleType { &raw const self.nest as *mut Locale_ELocaleType }
}

impl Locale_Payload {
    #[inline]
    pub unsafe fn isBogus(this: *const Self) -> bool { *(*this).type_() == Locale::eBOGUS }
}

impl Locale {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !op_eq(this, other) }

    #[inline]
    pub unsafe fn isBogus(this: *const Self) -> i8 { Locale_Payload::isBogus(&raw const (*this).payload) as i8 }
}
