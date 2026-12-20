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

use crate::imports::destroy_13;
use crate::lib::third_party::icu::source::common::unicode::rep::Replaceable;
#[cfg(feature = "v8")]
use crate::imports::{
    append_i32, do_append_u16, do_append_unicode_string, do_equals, do_equals_substring, do_index_of, do_index_of_i32,
    do_replace_u16, find_and_replace, index_of, temp_sub_string, u_strlen_78, unicode_string_vtable,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::char16ptr::{ConstChar16Ptr, to_u_char_ptr};

// The <iostream> include has been moved to unicode/ustream.h

// *
// Constant to be used in the UnicodeString(char *, int32_t, EInvariant) constructor
// which constructs a Unicode string from an invariant-character char * string.
// About invariant characters see utypes.h.
// This constructor has no runtime dependency on conversion code and is
// therefore recommended over ones taking a charset name string
// (where the empty string "" indicates invariant-character conversion).
//
// @stable ICU 3.2

// *
// \def UNICODE_STRING
// Obsolete macro approximating UnicodeString literals.
//
// Prior to the availability of C++11 and u"UTF-16 string literals",
// this macro was provided for portability and efficiency when
// initializing UnicodeStrings from literals.
//
// Since C++17 and ICU 76, you can use UTF-16 string literals with compile-time
// length determination:
// \code
// UnicodeString str(u"literal");
// if (str == u"other literal") { ... }
// \endcode
//
// The string parameter must be a C string literal.
// The length of the string, not including the terminating
// `NUL`, must be specified as a constant.
// @stable ICU 2.0

// *
// Unicode String literals in C++.
// Obsolete macro approximating UnicodeString literals.
// See UNICODE_STRING.
//
// The string parameter must be a C string literal.
// @stable ICU 2.0
// @see UNICODE_STRING

// *
// \def UNISTR_FROM_CHAR_EXPLICIT
// This can be defined to be empty or "explicit".
// If explicit, then the UnicodeString(char16_t) and UnicodeString(UChar32)
// constructors are marked as explicit, preventing their inadvertent use.
// @stable ICU 49

// Auto-"explicit" in ICU library code.

// Empty by default for source code compatibility.

// *
// \def UNISTR_FROM_STRING_EXPLICIT
// This can be defined to be empty or "explicit".
// If explicit, then the UnicodeString(const char *) and UnicodeString(const char16_t *)
// constructors are marked as explicit, preventing their inadvertent use.
//
// In particular, this helps prevent accidentally depending on ICU conversion code
// by passing a string literal into an API with a const UnicodeString & parameter.
// @stable ICU 49

// Auto-"explicit" in ICU library code.

// Empty by default for source code compatibility.

// *
// \def UNISTR_OBJECT_SIZE
// Desired sizeof(UnicodeString) in bytes.
// It should be a multiple of sizeof(pointer) to avoid unusable space for padding.
// The object size may want to be a multiple of 16 bytes,
// which is a common granularity for heap allocation.
//
// Any space inside the object beyond sizeof(vtable pointer) + 2
// is available for storing short strings inside the object.
// The bigger the object, the longer a string that can be stored inside the object,
// without additional heap allocation.
//
// Depending on a platform's pointer size, pointer alignment requirements,
// and struct padding, the compiler will usually round up sizeof(UnicodeString)
// to 4 * sizeof(pointer) (or 3 * sizeof(pointer) for P128 data models),
// to hold the fields for heap-allocated strings.
// Such a minimum size also ensures that the object is easily large enough
// to hold at least 2 char16_ts, for one supplementary code point (U16_MAX_LENGTH).
//
// sizeof(UnicodeString) >= 48 should work for all known platforms.
//
// For example, on a 64-bit machine where sizeof(vtable pointer) is 8,
// sizeof(UnicodeString) = 64 would leave space for
// (64 - sizeof(vtable pointer) - 2) / U_SIZEOF_UCHAR = (64 - 8 - 2) / 2 = 27
// char16_ts stored inside the object.
//
// The minimum object size on a 64-bit machine would be
// 4 * sizeof(pointer) = 4 * 8 = 32 bytes,
// and the internal buffer would hold up to 11 char16_ts in that case.
//
// @see U16_MAX_LENGTH
// @stable ICU 56

/// *
/// UnicodeString is a string class that stores Unicode characters directly and provides
/// similar functionality as the Java String and StringBuffer/StringBuilder classes.
/// It is a concrete implementation of the abstract class Replaceable (for transliteration).
///
/// The UnicodeString equivalent of std::string’s clear() is remove().
///
/// Starting with ICU 78, a UnicodeString is a C++ "range" of char16_t code units.
/// utfStringCodePoints() and unsafeUTFStringCodePoints() can be used to iterate over
/// the code points.
///
/// A UnicodeString may "alias" an external array of characters
/// (that is, point to it, rather than own the array)
/// whose lifetime must then at least match the lifetime of the aliasing object.
/// This aliasing may be preserved when returning a UnicodeString by value,
/// depending on the compiler and the function implementation,
/// via Return Value Optimization (RVO) or the move assignment operator.
/// (However, the copy assignment operator does not preserve aliasing.)
/// For details see the description of storage models at the end of the class API docs
/// and in the User Guide chapter linked from there.
///
/// The UnicodeString class is not suitable for subclassing.
///
/// For an overview of Unicode strings in C and C++ see the
/// [User Guide Strings chapter](https://unicode-org.github.io/icu/userguide/strings#strings-in-cc).
///
/// In ICU, a Unicode string consists of 16-bit Unicode *code units*.
/// A Unicode character may be stored with either one code unit
/// (the most common case) or with a matched pair of special code units
/// ("surrogates"). The data type for code units is char16_t.
/// For single-character handling, a Unicode character code *point* is a value
/// in the range 0..0x10ffff. ICU uses the UChar32 type for code points.
///
/// Indexes and offsets into and lengths of strings always count code units, not code points.
/// This is the same as with multi-byte char* strings in traditional string handling.
/// Operations on partial strings typically do not test for code point boundaries.
/// If necessary, the user needs to take care of such boundaries by testing for the code unit
/// values or by using functions like
/// UnicodeString::getChar32Start() and UnicodeString::getChar32Limit()
/// (or, in C, the equivalent macros U16_SET_CP_START() and U16_SET_CP_LIMIT(), see utf.h).
///
/// UnicodeString methods are more lenient with regard to input parameter values
/// than other ICU APIs. In particular:
/// - If indexes are out of bounds for a UnicodeString object
///  (< 0 or > length()) then they are "pinned" to the nearest boundary.
/// - If the buffer passed to an insert/append/replace operation is owned by the
///  target object, e.g., calling str.append(str), an extra copy may take place
///  to ensure safety.
/// - If primitive string pointer values (e.g., const char16_t * or char *)
///  for input strings are nullptr, then those input string parameters are treated
///  as if they pointed to an empty string.
///  However, this is *not* the case for char * parameters for charset names
///  or other IDs.
/// - Most UnicodeString methods do not take a UErrorCode parameter because
///  there are usually very few opportunities for failure other than a shortage
///  of memory, error codes in low-level C++ string methods would be inconvenient,
///  and the error code as the last parameter (ICU convention) would prevent
///  the use of default parameter values.
///  Instead, such methods set the UnicodeString into a "bogus" state
///  (see isBogus()) if an error occurs.
///
/// In string comparisons, two UnicodeString objects that are both "bogus"
/// compare equal (to be transitive and prevent endless loops in sorting),
/// and a "bogus" string compares less than any non-"bogus" one.
///
/// Const UnicodeString methods are thread-safe. Multiple threads can use
/// const methods on the same UnicodeString object simultaneously,
/// but non-const methods must not be called concurrently (in multiple threads)
/// with any other (const or non-const) methods.
///
/// Similarly, const UnicodeString & parameters are thread-safe.
/// One object may be passed in as such a parameter concurrently in multiple threads.
/// This includes the const UnicodeString & parameters for
/// copy construction, assignment, and cloning.
///
/// UnicodeString uses several storage methods.
/// String contents can be stored inside the UnicodeString object itself,
/// in an allocated and shared buffer, or in an outside buffer that is "aliased".
/// Most of this is done transparently, but careful aliasing in particular provides
/// significant performance improvements.
/// Also, the internal buffer is accessible via special functions.
/// For details see the
/// [User Guide Strings chapter](https://unicode-org.github.io/icu/userguide/strings#maximizing-performance-with-the-unicodestring-storage-model).
///
/// @see utf.h
/// @see utfiterator.h
/// @see utfStringCodePoints
/// @see unsafeUTFStringCodePoints
/// @see CharacterIterator
/// @stable ICU 2.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeString {
    pub base: Replaceable,
    /// The following are all the class fields that are stored
    /// in each UnicodeString object.
    /// Note that UnicodeString has virtual functions,
    /// therefore there is an implicit vtable pointer
    /// as the first real field.
    /// The fields should be aligned such that no padding is necessary.
    /// On 32-bit machines, the size should be 32 bytes,
    /// on 64-bit machines (8-byte pointers), it should be 40 bytes.
    ///
    /// We use a hack to achieve this.
    ///
    /// With at least some compilers, each of the following is forced to
    /// a multiple of sizeof(pointer) [the largest field base unit here is a data pointer],
    /// rounded up with additional padding if the fields do not already fit that requirement:
    /// - sizeof(class UnicodeString)
    /// - offsetof(UnicodeString, fUnion)
    /// - sizeof(fUnion)
    /// - sizeof(fStackFields)
    ///
    /// We optimize for the longest possible internal buffer for short strings.
    /// fUnion.fStackFields begins with 2 bytes for storage flags
    /// and the length of relatively short strings,
    /// followed by the buffer for short string contents.
    /// There is no padding inside fStackFields.
    ///
    /// Heap-allocated and aliased strings use fUnion.fFields.
    /// Both fStackFields and fFields must begin with the same fields for flags and short length,
    /// that is, those must have the same memory offsets inside the object,
    /// because the flags must be inspected in order to decide which half of fUnion is being used.
    /// We assume that the compiler does not reorder the fields.
    ///
    /// (Padding at the end of fFields is ok:
    /// As long as it is no larger than fStackFields, it is not wasted space.)
    ///
    /// For some of the history of the UnicodeString class fields layout, see
    /// - ICU ticket #11551 "longer UnicodeString contents in stack buffer"
    /// - ICU ticket #11336 "UnicodeString: recombine stack buffer arrays"
    /// - ICU ticket #8322 "why is sizeof(UnicodeString)==48?"
    /// /
    /// (implicit) *vtable;
    pub f_union: StackBufferOrFields,
}

/// *
/// Constant to be used in the UnicodeString(char *, int32_t, EInvariant) constructor
/// which constructs a Unicode string from an invariant-character char * string.
/// Use the macro US_INV instead of the full qualification for this value.
///
/// @see US_INV
/// @stable ICU 3.2
pub type EInvariant = u32;
impl UnicodeString {
    /// *
    /// @see EInvariant
    /// @stable ICU 3.2
    pub const INVARIANT: EInvariant = 0;
}

/// constants
pub type UnicodeStringEnum = u32;
impl UnicodeString {
    /// *
    /// Size of stack buffer for short strings.
    /// Must be at least U16_MAX_LENGTH for the single-code point constructor to work.
    /// @see UNISTR_OBJECT_SIZE
    pub const US_STACKBUF_SIZE: UnicodeStringEnum = ((64 - size_of::<*mut rt::c_void>() - 2) as i32 / 2) as u32;
    /// U+FFFF returned by charAt(invalid index)
    pub const INVALID_U_CHAR: UnicodeStringEnum = 0xffff;
    /// invalid hash code
    pub const INVALID_HASH_CODE: UnicodeStringEnum = 0;
    /// hash code for empty string
    pub const EMPTY_HASH_CODE: UnicodeStringEnum = 1;
    /// bit flag values for fLengthAndFlags
    /// this string is bogus, i.e., not valid or nullptr
    pub const IS_BOGUS: UnicodeStringEnum = 1;
    /// using fUnion.fStackFields instead of fUnion.fFields
    pub const USING_STACK_BUFFER: UnicodeStringEnum = 2;
    /// there is a refCount field before the characters in fArray
    pub const REF_COUNTED: UnicodeStringEnum = 4;
    /// do not write to this buffer
    pub const BUFFER_IS_READONLY: UnicodeStringEnum = 8;
    /// getBuffer(minCapacity) was called (is "open"),
    /// and releaseBuffer(newLength) must be called
    pub const OPEN_GET_BUFFER: UnicodeStringEnum = 16;
    pub const ALL_STORAGE_FLAGS: UnicodeStringEnum = 0x1f;
    /// remaining 11 bits for non-negative short length, or negative if long
    pub const LENGTH_SHIFT: UnicodeStringEnum = 5;
    pub const LENGTH1: UnicodeStringEnum = (1i32 << Self::LENGTH_SHIFT as i32) as u32;
    /// max non-negative short length (leaves top bit 0)
    pub const MAX_SHORT_LENGTH: UnicodeStringEnum = 0x3ff;
    /// short length < 0, real length is in fUnion.fFields.fLength
    pub const LENGTH_IS_LARGE: UnicodeStringEnum = 0xffe0;
    /// combined values for convenience
    pub const SHORT_STRING: UnicodeStringEnum = Self::USING_STACK_BUFFER;
    pub const LONG_STRING: UnicodeStringEnum = Self::REF_COUNTED;
    pub const READONLY_ALIAS: UnicodeStringEnum = Self::BUFFER_IS_READONLY;
    pub const WRITABLE_ALIAS: UnicodeStringEnum = 0;
}

/// The following are all the class fields that are stored
/// in each UnicodeString object.
/// Note that UnicodeString has virtual functions,
/// therefore there is an implicit vtable pointer
/// as the first real field.
/// The fields should be aligned such that no padding is necessary.
/// On 32-bit machines, the size should be 32 bytes,
/// on 64-bit machines (8-byte pointers), it should be 40 bytes.
///
/// We use a hack to achieve this.
///
/// With at least some compilers, each of the following is forced to
/// a multiple of sizeof(pointer) [the largest field base unit here is a data pointer],
/// rounded up with additional padding if the fields do not already fit that requirement:
/// - sizeof(class UnicodeString)
/// - offsetof(UnicodeString, fUnion)
/// - sizeof(fUnion)
/// - sizeof(fStackFields)
///
/// We optimize for the longest possible internal buffer for short strings.
/// fUnion.fStackFields begins with 2 bytes for storage flags
/// and the length of relatively short strings,
/// followed by the buffer for short string contents.
/// There is no padding inside fStackFields.
///
/// Heap-allocated and aliased strings use fUnion.fFields.
/// Both fStackFields and fFields must begin with the same fields for flags and short length,
/// that is, those must have the same memory offsets inside the object,
/// because the flags must be inspected in order to decide which half of fUnion is being used.
/// We assume that the compiler does not reorder the fields.
///
/// (Padding at the end of fFields is ok:
/// As long as it is no larger than fStackFields, it is not wasted space.)
///
/// For some of the history of the UnicodeString class fields layout, see
/// - ICU ticket #11551 "longer UnicodeString contents in stack buffer"
/// - ICU ticket #11336 "UnicodeString: recombine stack buffer arrays"
/// - ICU ticket #8322 "why is sizeof(UnicodeString)==48?"
/// /
/// (implicit) *vtable;
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct StackBufferOrFields {
    /// fStackFields is used iff (fLengthAndFlags&USING_STACK_BUFFER) else fFields is used.
    /// Each struct of the union must begin with fLengthAndFlags.
    pub f_stack_fields: UnicodeStringStackBufferOrFieldsStruct_2,
}

impl StackBufferOrFields {
    #[inline(always)]
    pub unsafe fn f_fields(&self) -> *mut UnicodeStringStackBufferOrFieldsStruct {
        &raw const self.f_stack_fields as *mut UnicodeStringStackBufferOrFieldsStruct
    }
}

/// fStackFields is used iff (fLengthAndFlags&USING_STACK_BUFFER) else fFields is used.
/// Each struct of the union must begin with fLengthAndFlags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeStringStackBufferOrFieldsStruct_2 {
    /// bit fields: see constants above
    pub f_length_and_flags: i16,
    /// buffer for short strings
    pub f_buffer: [u16; UnicodeString::US_STACKBUF_SIZE as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeStringStackBufferOrFieldsStruct {
    /// bit fields: see constants above
    pub f_length_and_flags: i16,
    /// number of characters in fArray if >127; else undefined
    pub f_length: i32,
    /// capacity of fArray (in char16_ts)
    pub f_capacity: i32,
    /// array pointer last to minimize padding for machines with P128 data model
    /// or pointer sizes that are not a power of 2
    /// the Unicode data
    pub f_array: *mut u16,
}

impl UnicodeString {
    /// *
    /// Internal string contents comparison, called by operator==.
    /// Requires: this & text not bogus and have same lengths.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn do_equals(this: *const Self, text: *const Self, len: i32) -> i8 {
        do_equals(this, Self::get_array_start(text), len)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeStringVtable {
    pub destroy: unsafe extern "C" fn(*mut UnicodeString),
    pub delete: unsafe extern "C" fn(*mut UnicodeString),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const UnicodeString) -> *mut rt::c_void,
    pub extract_between: unsafe extern "C" fn(*const UnicodeString, i32, i32, *mut UnicodeString),
    pub handle_replace_between: unsafe extern "C" fn(*mut UnicodeString, i32, i32, *const UnicodeString),
    pub copy: unsafe extern "C" fn(*mut UnicodeString, i32, i32, i32),
    pub has_meta_data: unsafe extern "C" fn(*const UnicodeString) -> i8,
    pub clone: unsafe extern "C" fn(*const UnicodeString) -> *mut UnicodeString,
    pub get_length: unsafe extern "C" fn(*const UnicodeString) -> i32,
    pub get_char_at: unsafe extern "C" fn(*const UnicodeString, i32) -> u16,
    pub get_char32_at: unsafe extern "C" fn(*const UnicodeString, i32) -> i32,
}

impl rt::Destroy for UnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeString) { destroy_13(this) }
}

impl UnicodeString {
    // ========================================
    // Inline members
    // ========================================

    // ========================================
    // Privates
    // ========================================

    /// Pin start and limit to acceptable values.
    #[inline]
    pub unsafe fn pin_index(this: *const Self, start: *mut i32) {
        // pin index
        if *start < 0 {
            *start = 0;
        } else if *start > Self::length(this) {
            *start = Self::length(this);
        }
    }

    #[inline]
    pub unsafe fn pin_indices(this: *const Self, start: *mut i32, _length: *mut i32) {
        // pin indices
        let len = Self::length(this);
        if *start < 0 {
            *start = 0;
        } else if *start > len {
            *start = len;
        }
        if *_length < 0 {
            *_length = 0;
        } else if *_length > len.wrapping_sub(*start) {
            *_length = len.wrapping_sub(*start);
        }
    }

    #[inline]
    pub unsafe fn get_array_start(this: *const Self) -> *const u16 {
        if ((*(*this).f_union.f_fields()).f_length_and_flags as i32 & Self::USING_STACK_BUFFER as i32) != 0 {
            &raw const (*this).f_union.f_stack_fields.f_buffer as *const u16
        } else {
            (*(*this).f_union.f_fields()).f_array
        }
    }

    // ========================================
    // Constructors
    // ========================================

    // ========================================
    // Default constructor
    // ========================================

    /// * Construct an empty UnicodeString.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Replaceable) = Replaceable::new();
        (*this).base.base.vptr = (unicode_string_vtable.p() as *const usize).add(2) as *const rt::Table;
        (*this).f_union.f_stack_fields.f_length_and_flags = Self::SHORT_STRING as i16;
    }

    /// ========================================
    /// Read-only implementation methods
    /// ========================================
    #[inline]
    pub unsafe fn has_short_length(this: *const Self) -> i8 {
        ((*(*this).f_union.f_fields()).f_length_and_flags >= 0) as i8
    }

    #[inline]
    pub unsafe fn get_short_length(this: *const Self) -> i32 {
        // fLengthAndFlags must be non-negative -> short length >= 0
        // and arithmetic or logical shift does not matter.
        (*(*this).f_union.f_fields()).f_length_and_flags as i32 >> Self::LENGTH_SHIFT
    }

    // Length operations

    /// *
    /// Return the length of the UnicodeString object.
    /// The length is the number of char16_t code units are in the UnicodeString.
    /// If you want the number of code points, please use countChar32().
    /// @return the length of the UnicodeString object
    /// @see countChar32
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        if Self::has_short_length(this) != 0 {
            Self::get_short_length(this)
        } else {
            (*(*this).f_union.f_fields()).f_length
        }
    }

    /// *
    /// Determine if this object contains a valid string.
    /// A bogus string has no value. It is different from an empty string,
    /// although in both cases isEmpty() returns true and length() returns 0.
    /// setToBogus() and isBogus() can be used to indicate that no string value is available.
    /// For a bogus string, getBuffer() and getTerminatedBuffer() return nullptr, and
    /// length() returns 0.
    ///
    /// @return true if the string is bogus/invalid, false otherwise
    /// @see setToBogus()
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn is_bogus(this: *const Self) -> i8 {
        (*(*this).f_union.f_fields()).f_length_and_flags as i8 & Self::IS_BOGUS as i8
    }

    /// *
    /// Get a read-only pointer to the internal buffer.
    /// This can be called at any time on a valid UnicodeString.
    ///
    /// It returns 0 if the string is bogus, or
    /// during an "open" getBuffer(minCapacity).
    ///
    /// It can be called as many times as desired.
    /// The pointer that it returns will remain valid until the UnicodeString object is modified,
    /// at which time the pointer is semantically invalidated and must not be used any more.
    ///
    /// The capacity of the buffer can be determined with getCapacity().
    /// The part after length() may or may not be initialized and valid,
    /// depending on the history of the UnicodeString object.
    ///
    /// The buffer contents is (probably) not NUL-terminated.
    /// You can check if it is with
    /// `(s.length() < s.getCapacity() && buffer[s.length()]==0)`.
    /// (See getTerminatedBuffer().)
    ///
    /// The buffer may reside in read-only memory. Its contents must not
    /// be modified.
    ///
    /// @return a read-only pointer to the internal string buffer,
    ///        or nullptr if the string is empty or bogus
    ///
    /// @see getBuffer(int32_t minCapacity)
    /// @see getTerminatedBuffer()
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn get_buffer(this: *const Self) -> *const u16 {
        if ((*(*this).f_union.f_fields()).f_length_and_flags as i32
            & (Self::IS_BOGUS as i32 | Self::OPEN_GET_BUFFER as i32))
            != 0
        {
            std::ptr::null::<u16>()
        } else if ((*(*this).f_union.f_fields()).f_length_and_flags as i32 & Self::USING_STACK_BUFFER as i32) != 0 {
            &raw const (*this).f_union.f_stack_fields.f_buffer as *const u16
        } else {
            (*(*this).f_union.f_fields()).f_array
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn do_equals_substring(
        this: *const Self,
        start: i32,
        this_length: i32,
        src_text: *const Self,
        mut src_start: i32,
        mut src_length: i32,
    ) -> i8 {
        if Self::is_bogus(src_text) != 0 {
            Self::is_bogus(this)
        } else {
            Self::pin_indices(src_text, &raw mut src_start, &raw mut src_length);
            (Self::is_bogus(this) == 0
                && do_equals_substring(
                    this,
                    start,
                    this_length,
                    Self::get_array_start(src_text),
                    src_start,
                    src_length,
                ) != 0) as i8
        }
    }

    // ========================================
    // Read-only operations
    // ========================================

    // Comparison - bitwise only - for international comparison use collation

    /// *
    /// Equality operator. Performs only bitwise comparison.
    /// @param text The UnicodeString to compare to this one.
    /// @return true if `text` contains the same characters as this one,
    /// false otherwise.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn eq_unicode_string(this: *const Self, text: *const Self) -> bool {
        if Self::is_bogus(this) != 0 {
            Self::is_bogus(text) != 0
        } else {
            let len = Self::length(this);
            let text_length = Self::length(text);
            Self::is_bogus(text) == 0 && len == text_length && Self::do_equals(this, text, len) != 0
        }
    }

    /// *
    /// Inequality operator. Performs only bitwise comparison.
    /// @param text The UnicodeString to compare to this one.
    /// @return false if `text` contains the same characters as this one,
    /// true otherwise.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn ne(this: *const Self, text: *const Self) -> bool { !Self::eq_unicode_string(this, text) }

    /// *
    /// Locate in this the first occurrence in the range
    /// [`start`, `start + length`) of the characters
    /// in `srcText` in the range
    /// [`srcStart`, `srcStart + srcLength`),
    /// using bitwise comparison.
    /// @param srcText The text to search for.
    /// @param srcStart the offset into `srcText` at which
    /// to start matching
    /// @param srcLength the number of characters in `srcText` to match
    /// @param start the offset into this at which to start matching
    /// @param length the number of characters in this to search
    /// @return The offset into this of the start of `text`,
    /// or -1 if not found.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_of_with_src_start(
        this: *const Self,
        src_text: *const Self,
        mut src_start: i32,
        mut src_length: i32,
        start: i32,
        _length: i32,
    ) -> i32 {
        if Self::is_bogus(src_text) == 0 {
            Self::pin_indices(src_text, &raw mut src_start, &raw mut src_length);
            if src_length > 0 {
                return index_of(this, Self::get_array_start(src_text), src_start, src_length, start, _length);
            }
        }
        -1
    }

    // Searching - bitwise only

    /// *
    /// Locate in this the first occurrence of the characters in `text`,
    /// using bitwise comparison.
    /// @param text The text to search for.
    /// @return The offset into this of the start of `text`,
    /// or -1 if not found.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_of(this: *const Self, text: *const Self) -> i32 {
        Self::index_of_with_src_start(this, text, 0, Self::length(text), 0, Self::length(this))
    }

    /// *
    /// Locate in this the first occurrence of the characters in `text`
    /// starting at offset `start`, using bitwise comparison.
    /// @param text The text to search for.
    /// @param start The offset at which searching will start.
    /// @return The offset into this of the start of `text`,
    /// or -1 if not found.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_of_with_start(this: *const Self, text: *const Self, mut start: i32) -> i32 {
        Self::pin_index(this, &raw mut start);
        Self::index_of_with_src_start(this, text, 0, Self::length(text), start, Self::length(this).wrapping_sub(start))
    }

    /// *
    /// Locate in this the first occurrence of the code point `c`
    /// in the range [`start`, `start + length`),
    /// using bitwise comparison.
    ///
    /// @param c The code point to search for.
    /// @param start the offset into this at which to start matching
    /// @param length the number of characters in this to search
    /// @return The offset into this of `c`, or -1 if not found.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_of_i32_with_start(this: *const Self, c: i32, start: i32, _length: i32) -> i32 {
        do_index_of_i32(this, c, start, _length)
    }

    /// *
    /// Locate in this the first occurrence of the BMP code point `c`,
    /// using bitwise comparison.
    /// @param c The code unit to search for.
    /// @return The offset into this of `c`, or -1 if not found.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_of_u16(this: *const Self, c: u16) -> i32 { do_index_of(this, c, 0, Self::length(this)) }

    /// *
    /// Locate in this the first occurrence of the code point `c`,
    /// using bitwise comparison.
    ///
    /// @param c The code point to search for.
    /// @return The offset into this of `c`, or -1 if not found.
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_of_i32(this: *const Self, c: i32) -> i32 {
        Self::index_of_i32_with_start(this, c, 0, Self::length(this))
    }

    /// *
    /// Determine if this starts with the characters in `text`
    /// @param text The text to match.
    /// @return true if this starts with the characters in `text`,
    /// false otherwise
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn starts_with(this: *const Self, text: *const Self) -> i8 {
        Self::do_equals_substring(this, 0, Self::length(text), text, 0, Self::length(text))
    }

    /// *
    /// Determine if this starts with the characters in `srcChars`
    /// @param srcChars The characters to match.
    /// @param srcLength the number of characters in `srcChars`
    /// @return true if this starts with the characters in `srcChars`,
    /// false otherwise
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn starts_with_const_char16_ptr(
        this: *const Self,
        src_chars: *mut ConstChar16Ptr,
        mut src_length: i32,
    ) -> i8 {
        if src_length < 0 {
            src_length = u_strlen_78(to_u_char_ptr(ConstChar16Ptr::to_u16_ptr(src_chars)));
        }
        do_equals_substring(this, 0, src_length, ConstChar16Ptr::to_u16_ptr(src_chars), 0, src_length)
    }

    // Search and replace operations

    /// *
    /// Replace all occurrences of characters in oldText with the characters
    /// in newText
    /// @param oldText the text containing the search text
    /// @param newText the text containing the replacement text
    /// @return a reference to this
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_and_replace(this: *mut Self, old_text: *const Self, new_text: *const Self) -> *mut Self {
        find_and_replace(
            this,
            0,
            Self::length(this),
            old_text,
            0,
            Self::length(old_text),
            new_text,
            0,
            Self::length(new_text),
        )
    }

    /// *
    /// Create a temporary substring for the specified range.
    /// Same as tempSubString(start, length) except that the substring range
    /// is specified as a (start, limit) pair (with an exclusive limit index)
    /// rather than a (start, length) pair.
    /// @param start offset of the first character visible in the substring
    /// @param limit offset immediately following the last character visible in the substring
    /// @return a read-only alias UnicodeString object for the substring
    /// @stable ICU 4.4
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn temp_sub_string_between(ret: *mut Self, this: *const Self, start: i32, limit: i32) {
        temp_sub_string(ret, this, start, limit.wrapping_sub(start));
    }

    #[inline]
    pub unsafe fn do_char_at(this: *const Self, offset: i32) -> u16 {
        if (offset as u32) < Self::length(this) as u32 {
            *Self::get_array_start(this).offset(offset as isize)
        } else {
            Self::INVALID_U_CHAR as u16
        }
    }

    // Character access

    /// *
    /// Return the code unit at offset `offset`.
    /// If the offset is not valid (0..length()-1) then U+ffff is returned.
    /// @param offset a valid offset into the text
    /// @return the code unit at offset `offset`
    ///        or 0xffff if the offset is not valid for this string
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn char_at(this: *const Self, offset: i32) -> u16 { Self::do_char_at(this, offset) }

    /// *
    /// Return the code unit at offset `offset`.
    /// If the offset is not valid (0..length()-1) then U+ffff is returned.
    /// @param offset a valid offset into the text
    /// @return the code unit at offset `offset`
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn index(this: *const Self, offset: i32) -> u16 { Self::do_char_at(this, offset) }

    /// *
    /// Determine if this string is empty.
    /// @return true if this string contains 0 characters, false otherwise.
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> i8 {
        // Arithmetic or logical right shift does not matter: only testing for 0.
        ((*(*this).f_union.f_fields()).f_length_and_flags as i32 >> Self::LENGTH_SHIFT == 0) as i8
    }

    /// None of the following does releaseArray().
    /// ========================================
    /// Write implementation methods
    /// ========================================
    #[inline]
    pub unsafe fn set_zero_length(this: *mut Self) {
        (*(*this).f_union.f_fields()).f_length_and_flags &= Self::ALL_STORAGE_FLAGS as i16;
    }

    #[inline]
    pub unsafe fn set_to_empty(this: *mut Self) {
        (*(*this).f_union.f_fields()).f_length_and_flags = Self::SHORT_STRING as i16;
    }

    /// *
    /// Append the code unit `srcChar` to the UnicodeString object.
    /// @param srcChar the code unit to append
    /// @return a reference to this
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn append(this: *mut Self, src_char: u16) -> *mut Self { do_append_u16(this, &raw const src_char, 0, 1) }

    // Append operations

    /// *
    /// Append operator. Append the code unit `ch` to the UnicodeString
    /// object.
    /// @param ch the code unit to be appended
    /// @return a reference to this
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_assign(this: *mut Self, ch: u16) -> *mut Self { do_append_u16(this, &raw const ch, 0, 1) }

    /// *
    /// Append operator. Append the code point `ch` to the UnicodeString
    /// object.
    /// @param ch the code point to be appended
    /// @return a reference to this
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_assign_i32(this: *mut Self, ch: i32) -> *mut Self { append_i32(this, ch) }

    /// *
    /// Append operator. Append the characters in `srcText` to the
    /// UnicodeString object. `srcText` is not modified.
    /// @param srcText the source for the new characters
    /// @return a reference to this
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_assign_unicode_string(this: *mut Self, src_text: *const Self) -> *mut Self {
        do_append_unicode_string(this, src_text, 0, Self::length(src_text))
    }

    // Remove operations

    /// *
    /// Removes all characters from the UnicodeString object and clears the bogus flag.
    /// This is the UnicodeString equivalent of std::string’s clear().
    ///
    /// @return a reference to this
    /// @see setToBogus
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn remove(this: *mut Self) -> *mut Self {
        // remove() of a bogus string makes the string empty and non-bogus
        if Self::is_bogus(this) != 0 {
            Self::set_to_empty(this);
        } else {
            Self::set_zero_length(this);
        }
        this
    }

    /// *
    /// Remove the characters in the range
    /// [`start`, `start + length`) from the UnicodeString object.
    /// @param start the offset of the first character to remove
    /// @param length the number of characters to remove
    /// @return a reference to this
    /// @stable ICU 2.0
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn remove_with_start(this: *mut Self, start: i32, _length: i32) -> *mut Self {
        if start <= 0 && _length == i32::MAX {
            // remove(guaranteed everything) of a bogus string makes the string empty and non-bogus
            return Self::remove(this);
        }
        do_replace_u16(this, start, _length, std::ptr::null::<u16>(), 0, 0)
    }
}
