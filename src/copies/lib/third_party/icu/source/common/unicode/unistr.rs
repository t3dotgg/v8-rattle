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

use crate::imports::{do_append, do_equals, do_replace, to_utf8, un_bogus, unicode_string_vtable};
use crate::lib::string::string;
use crate::lib::string_view::u16string_view;
use crate::lib::third_party::icu::source::common::unicode::bytestream::StringByteSink;
use crate::lib::third_party::icu::source::common::unicode::char16ptr::{to_u16_string_view, to_u16_string_view_nullable};
use crate::lib::third_party::icu::source::common::unicode::rep::Replaceable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use rt::{Place as _, Ptr, Text as _};

impl UnicodeString {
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
    pub unsafe fn eq(&self, text: Ptr<[u16; 4]>) -> bool {
        let sv = to_u16_string_view(u16string_view::from_value(text.cast()));
        let mut len: u32 = 0; // unsigned to avoid a compiler warning
        self.is_bogus() == 0
            && {
                len = self.length() as u32;
                len
            } == sv.length() as u32
            && do_equals(self.p().raw(), sv.data().raw(), len as i32) != 0
    }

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
    pub unsafe fn to_utf8_string(&self, result: Ptr<string>) -> Ptr<string> {
        rt::scoped!(StringByteSink, sbs = StringByteSink::with_initial_append_capacity(result, self.length()));
        to_utf8(self.p().raw(), sbs.base.p().raw());
        result
    }

    /// Assignment operator. Replaces the characters in this UnicodeString
    /// with a copy of the characters from the `src`
    /// which is, or which is implicitly convertible to,
    /// a std::u16string_view or (if U_SIZEOF_WCHAR_T==2) std::wstring_view.
    ///
    /// @param src The string view containing the characters to copy.
    /// @return a reference to this
    /// @stable ICU 76
    #[inline]
    pub unsafe fn assign(&self, src: Ptr<[u16; 7]>) -> Ptr<Self> {
        un_bogus(self.p().raw());
        Ptr::new(do_replace(
            self.p().raw(),
            0,
            self.length(),
            rt::same_bytes(to_u16_string_view(u16string_view::from_value(src.cast()))),
        ))
    }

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
    pub unsafe fn construct_from_u16(&self, text: Ptr<[u16; 21]>) {
        *self.p().cast::<Replaceable>().m() = Replaceable::new();
        self.m().vptr = unicode_string_vtable.p().cast::<usize>().add(2).cast();
        self.f_union.f_fields().m().f_length_and_flags = Self::SHORT_STRING as i16;
        do_append(self.p().raw(), rt::same_bytes(to_u16_string_view_nullable(text)));
    }
}
