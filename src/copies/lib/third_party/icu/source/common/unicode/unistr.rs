// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1998-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// File unistr.h
//
// Modification History:
//
//   Date        Name        Description
//   09/25/98    stephen     Creation.
//   11/11/98    stephen     Changed per 11/9 code review.
//   04/20/99    stephen     Overhauled per 4/16 code review.
//   11/18/99    aliu        Made to inherit from Replaceable.  Added method
//                           handleReplaceBetween(); other methods unchanged.
//   06/25/01    grhoten     Remove dependency on iostream.
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/unistr.h

use crate::imports::{UnicodeString_VTABLE, doAppend, doEquals, doReplace, toUTF8, unBogus};
use crate::lib::__string::char_traits::char_traits_u16;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::bytestream::StringByteSink_string;
use crate::lib::third_party::icu::source::common::unicode::char16ptr::{
    toU16StringView, toU16StringViewNullable_u16_array_void,
};
use crate::lib::third_party::icu::source::common::unicode::rep::Replaceable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;

impl UnicodeString {
    /// *
    /// Equality operator. Performs only bitwise comparison with `text`
    /// which is, or which is implicitly convertible to,
    /// a std::u16string_view or (if U_SIZEOF_WCHAR_T==2) std::wstring_view.
    ///
    /// For performance, you can use UTF-16 string literals with compile-time
    /// length determination:
    /// \code
    /// UnicodeString str = ...;
    /// if (str == u"literal") { ... }
    /// \endcode
    /// @param text The string view to compare to this string.
    /// @return true if `text` contains the same characters as this one, false otherwise.
    /// @stable ICU 76
    #[inline]
    pub unsafe fn op_eq_u16_array_void(this: *const Self, text: *const [u16; 4]) -> bool {
        let sv = toU16StringView(basic_string_view::<u16, char_traits_u16>::new_u16_ptr(text as *const u16));
        let mut len: u32 = 0; // unsigned to avoid a compiler warning
        Self::isBogus(this) == 0
            && {
                len = Self::length(this) as u32;
                len
            } == sv.length() as u32
            && doEquals(this, sv.data(), len as i32) != 0
    }

    /// *
    /// Convert the UnicodeString to UTF-8 and append the result
    /// to a standard string.
    /// Unpaired surrogates are replaced with U+FFFD.
    /// Calls toUTF8().
    ///
    /// @tparam StringClass A std::string or a std::u8string (or a compatible type)
    /// @param result A std::string or a std::u8string (or a compatible object)
    ///       to which the UTF-8 version of the string is appended.
    /// @return The string object.
    /// @stable ICU 4.2
    /// @see toUTF8
    #[inline]
    pub unsafe fn toUTF8String_string(this: *const Self, result: *mut basic_string<i8>) -> *mut basic_string<i8> {
        let mut sbs = StringByteSink_string::new_i32(result, Self::length(this));
        let _sbs = rt::guard(&raw mut sbs);
        toUTF8(this, &raw mut sbs.base);
        result
    }

    /// *
    /// Assignment operator. Replaces the characters in this UnicodeString
    /// with a copy of the characters from the `src`
    /// which is, or which is implicitly convertible to,
    /// a std::u16string_view or (if U_SIZEOF_WCHAR_T==2) std::wstring_view.
    ///
    /// @param src The string view containing the characters to copy.
    /// @return a reference to this
    /// @stable ICU 76
    #[inline]
    pub unsafe fn op_assign_u16_array_void(this: *mut Self, src: *const [u16; 7]) -> *mut Self {
        unBogus(this);
        doReplace(
            this,
            0,
            Self::length(this),
            toU16StringView(basic_string_view::<u16, char_traits_u16>::new_u16_ptr(src as *const u16)),
        )
    }

    /// *
    /// Constructor from `text`
    /// which is, or which is implicitly convertible to,
    /// a std::u16string_view or (if U_SIZEOF_WCHAR_T==2) std::wstring_view.
    /// The string is bogus if the string view is too long.
    ///
    /// If you need a UnicodeString but need not copy the string view contents,
    /// then you can call the UnicodeString::readOnlyAlias() function instead of this constructor.
    ///
    /// @param text UTF-16 string
    /// @stable ICU 76
    #[inline]
    pub unsafe fn ctor_u16_array_void(this: *mut Self, text: *const [u16; 21]) {
        *(this as *mut Replaceable) = Replaceable::new();
        (*this).base.base.vptr = (UnicodeString_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        (*(*this).fUnion.fFields()).fLengthAndFlags = Self::kShortString as i16;
        doAppend(this, toU16StringViewNullable_u16_array_void(text));
    }
}
