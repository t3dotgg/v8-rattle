// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-printers.h

use crate::lib::optional::{NULLOPT, nullopt_t, optional};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{string, wstring};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparison, PointerPrinter, UniversalPrinter, UniversalPrinterNulloptT, UniversalPrinterOptional,
    UniversalTersePrinter, print_to_bool, print_to_f32, print_to_f64, print_to_i8, print_to_mutrtcvoid,
    print_to_string_, print_to_wstring, universal_print_2,
};
use rt::offset_of;

impl PointerPrinter {
    #[inline]
    pub unsafe fn print_value_void(p: *mut rt::c_void, os: *mut ostream) {
        if p.is_null() {
            print_str(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::shl_void(os, p);
        }
    }
}

/// Select the best printer in the following order:
///  - Print containers (they have begin/end/etc).
///  - Print function pointers.
///  - Print object pointers.
///  - Print protocol buffers.
///  - Use the stream operator, if available.
///  - Print types convertible to intmax_t.
///  - Print types convertible to StringView, if available.
///  - Fallback to printing the raw bytes of the object.
pub unsafe fn print_with_fallback(value: *mut rt::c_void, os: *mut ostream) {
    PointerPrinter::print_value_void(value, os);
}

impl FormatForComparison {
    #[inline]
    pub unsafe fn format_f32(ret: *mut string, value: *const f32) { print_to_string_f32(ret, value); }

    #[inline]
    pub unsafe fn format_f64_optional(ret: *mut string, value: *const optional<f64>) {
        print_to_string_f64_optional(ret, value);
    }
}

/// Formats a comparison assertion (e.g. ASSERT_EQ, EXPECT_LT, and etc)
/// operand to be used in a failure message.  The type (but not value)
/// of the other operand may affect the format.  This allows us to
/// print a char* as a raw pointer when it is compared against another
/// char* or void*, and print it as a C string when it is compared
/// against an std::string object, for example.
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn format_for_comparison_failure_message_f32(ret: *mut string, value: *const f32, p2: *const f32) {
    FormatForComparison::format_f32(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_f64(ret: *mut string, value: *const optional<f64>, p2: nullopt_t) {
    FormatForComparison::format_f64_optional(ret, value);
}

/// Prints the given value using the << operator if it has one;
/// otherwise prints the bytes in it.  This is what
/// UniversalPrinter<T>::Print() does when PrintTo() is not specialized
/// or overloaded for type T.
///
/// A user can override this behavior for a class type Foo by defining
/// an overload of PrintTo() in the namespace where Foo is defined.  We
/// give the user this option as sometimes defining a << operator for
/// Foo is not desirable (e.g. the coding style may prevent doing it,
/// or there is already a << operator but it doesn't do what the user
/// wants).
pub unsafe fn print_to(value: *mut rt::c_void, os: *mut ostream) { print_with_fallback(value, os); }

/// The default resolution used to print floating-point values uses only
/// 6 digits, which can be confusing if a test compares two values whose
/// difference lies in the 7th digit.  So we'd like to print out numbers
/// in full precision.
/// However if the value is something simple like 1.1, full will print a
/// long string like 1.100000001 due to floating-point numbers not using
/// a base of 10.  This routiune returns an appropriate resolution for a
/// given floating-point number, that is, 6 if it will be accurate, or a
/// max_digits10 value (full precision) if it won't,  for values between
/// 0.0001 and one million.
/// It does this by computing what those digits would be (by multiplying
/// by an appropriate power of 10), then dividing by that power again to
/// see if gets the original value back.
/// A similar algorithm applies for values larger than one million; note
/// that for those values, we must divide to get a six-digit number, and
/// then multiply to possibly get the original value again.
pub unsafe fn appropriate_resolution_f64(mut val: f64) -> i32 {
    let full: i32 = 17;
    if val < 0.0 {
        val = -val;
    }
    if val < 1e06 {
        let mut mulfor6: f64 = 1e10;
        // Without these static casts, the template instantiation for float would
        // fail to compile when -Wdouble-promotion is enabled, as the arithmetic and
        // comparison logic would promote floats to doubles.
        if val >= 100000.0 {
            // 100,000 to 999,999
            mulfor6 = 1.0;
        } else if val >= 10000.0 {
            mulfor6 = 1e1;
        } else if val >= 1000.0 {
            mulfor6 = 1e2;
        } else if val >= 100.0 {
            mulfor6 = 1e3;
        } else if val >= 10.0 {
            mulfor6 = 1e4;
        } else if val >= 1.0 {
            mulfor6 = 1e5;
        } else if val >= 0.1 {
            mulfor6 = 1e6;
        } else if val >= 0.01 {
            mulfor6 = 1e7;
        } else if val >= 0.001 {
            mulfor6 = 1e8;
        } else if val >= 0.0001 {
            mulfor6 = 1e9;
        }
        if rt::f64_to_i32(val * mulfor6 + 0.5) as f64 / mulfor6 == val {
            return 6;
        }
    } else if val < 1e10 {
        let mut divfor6: f64 = 1.0;
        if val >= 1e9 {
            // 1,000,000,000 to 9,999,999,999
            divfor6 = 1e04;
        } else if val >= 1e8 {
            // 100,000,000 to 999,999,999
            divfor6 = 1e03;
        } else if val >= 1e7 {
            // 10,000,000 to 99,999,999
            divfor6 = 1e02;
        } else if val >= 1e6 {
            // 1,000,000 to 9,999,999
            divfor6 = 1e01;
        }
        if rt::f64_to_i32(val / divfor6 + 0.5) as f64 * divfor6 == val {
            return 6;
        }
    }
    full
}

pub unsafe fn appropriate_resolution_f32(mut val: f32) -> i32 {
    let full: i32 = 9;
    if val < 0.0 {
        val = -val;
    }
    if val < 1e06 {
        let mut mulfor6 = 1e10f64 as f32;
        // Without these static casts, the template instantiation for float would
        // fail to compile when -Wdouble-promotion is enabled, as the arithmetic and
        // comparison logic would promote floats to doubles.
        if val >= 100000.0f64 as f32 {
            // 100,000 to 999,999
            mulfor6 = 1.0f64 as f32;
        } else if val >= 10000.0f64 as f32 {
            mulfor6 = 1e1f64 as f32;
        } else if val >= 1000.0f64 as f32 {
            mulfor6 = 1e2f64 as f32;
        } else if val >= 100.0f64 as f32 {
            mulfor6 = 1e3f64 as f32;
        } else if val >= 10.0f64 as f32 {
            mulfor6 = 1e4f64 as f32;
        } else if val >= 1.0f64 as f32 {
            mulfor6 = 1e5f64 as f32;
        } else if val >= 0.1f64 as f32 {
            mulfor6 = 1e6f64 as f32;
        } else if val >= 0.01f64 as f32 {
            mulfor6 = 1e7f64 as f32;
        } else if val >= 0.001f64 as f32 {
            mulfor6 = 1e8f64 as f32;
        } else if val >= 0.0001f64 as f32 {
            mulfor6 = 1e9f64 as f32;
        }
        if rt::f32_to_i32(val * mulfor6 + 0.5f64 as f32) as f32 / mulfor6 == val {
            return 6;
        }
    } else if val < 1e10f64 as f32 {
        let mut divfor6 = 1.0f64 as f32;
        if val >= 1e9f64 as f32 {
            // 1,000,000,000 to 9,999,999,999
            divfor6 = 1e04;
        } else if val >= 1e8f64 as f32 {
            // 100,000,000 to 999,999,999
            divfor6 = 1e03;
        } else if val >= 1e7f64 as f32 {
            // 10,000,000 to 99,999,999
            divfor6 = 1e02;
        } else if val >= 1e6f64 as f32 {
            // 1,000,000 to 9,999,999
            divfor6 = 1e01;
        }
        if rt::f32_to_i32(val / divfor6 + 0.5f64 as f32) as f32 * divfor6 == val {
            return 6;
        }
    }
    full
}

impl UniversalPrinter {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_bool(value: bool, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_bool(value, os);
    }

    #[inline]
    pub unsafe fn print_i8(value: i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_i8(value, os);
    }

    #[inline]
    pub unsafe fn print_f64(value: f64, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_f64(value, os);
    }

    #[inline]
    pub unsafe fn print_f32(value: f32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_f32(value, os);
    }

    #[inline]
    pub unsafe fn print_mutrtcvoid(value: *const *mut rt::c_void, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), os);
    }

    #[inline]
    pub unsafe fn print_string(value: *const string, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_string_(value, os);
    }

    #[inline]
    pub unsafe fn print_wstring(value: *const wstring, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_wstring(value, os);
    }

    #[inline]
    pub unsafe fn print_void_2(value: *mut rt::c_void, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to(value, os);
    }
}

impl UniversalPrinterOptional<optional<f64>> {
    #[inline]
    pub unsafe fn print_f64(value: *const optional<f64>, os: *mut ostream) {
        if !(*value).to_bool() {
            universal_print_2::<nullopt_t, UniversalPrinterNulloptT>(NULLOPT, os);
        } else {
            print_i8(os, b'(' as i8);
            universal_print_f64(*optional::<f64>::deref(value), os);
            print_i8(os, b')' as i8);
        }
    }
}

impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn print_bool(value: bool, os: *mut ostream) { universal_print_bool(value, os); }

    #[inline]
    pub unsafe fn print_i8(value: i8, os: *mut ostream) { universal_print_i8(value, os); }

    #[inline]
    pub unsafe fn print_f64(value: f64, os: *mut ostream) { universal_print_f64(value, os); }

    #[inline]
    pub unsafe fn print_f32(value: f32, os: *mut ostream) { universal_print_f32(value, os); }

    #[inline]
    pub unsafe fn print_mutrtcvoid(value: *const *mut rt::c_void, os: *mut ostream) {
        universal_print_mutrtcvoid(value, os);
    }

    #[inline]
    pub unsafe fn print_f64_optional(value: *const optional<f64>, os: *mut ostream) {
        universal_print_f64_optional(value, os);
    }

    #[inline]
    pub unsafe fn print_void_2(value: *mut rt::c_void, os: *mut ostream) { universal_print_void(value, os); }
}

// Google Test - The Google C++ Testing and Mocking Framework
//
// This file implements a universal value printer that can print a
// value of any type T:
//
//   void ::testing::internal::UniversalPrinter<T>::Print(value, ostream_ptr);
//
// A user can teach this function how to print a class type T by
// defining either operator<<() or PrintTo() in the namespace that
// defines T.  More specifically, the FIRST defined function in the
// following list will be used (assuming T is defined in namespace
// foo):
//
//   1. foo::PrintTo(const T&, ostream*)
//   2. operator<<(ostream&, const T&) defined in either foo or the
//      global namespace.
// * Prefer AbslStringify(..) to operator<<(..), per https://abseil.io/tips/215.
// * Define foo::PrintTo(..) if the type already has AbslStringify(..), but an
//   alternative presentation in test results is of interest.
//
// However if T is an STL-style container then it is printed element-wise
// unless foo::PrintTo(const T&, ostream*) is defined. Note that
// operator<<() is ignored for container types.
//
// If none of the above is defined, it will print the debug string of
// the value if it is a protocol buffer, or print the raw bytes in the
// value otherwise.
//
// To aid debugging: when T is a reference type, the address of the
// value is also printed; when T is a (const) char pointer, both the
// pointer value and the NUL-terminated string it points to are
// printed.
//
// We also provide some convenient wrappers:
//
//   // Prints a value to a string.  For a (const or not) char
//   // pointer, the NUL-terminated string (but not the pointer) is
//   // printed.
//   std::string ::testing::PrintToString(const T& value);
//
//   // Prints a value tersely: for a reference type, the referenced
//   // value (but not the address) is printed; for a (const or not) char
//   // pointer, the NUL-terminated string (but not the pointer) is
//   // printed.
//   void ::testing::internal::UniversalTersePrint(const T& value, ostream*);
//
//   // Prints value using the type inferred by the compiler.  The difference
//   // from UniversalTersePrint() is that this function prints both the
//   // pointer and the NUL-terminated string for a (const or not) char pointer.
//   void ::testing::internal::universal_print(const T& value, ostream*);
//
//   // Prints the fields of a tuple tersely to a string vector, one
//   // element for each field. Tuple support must be enabled in
//   // gtest-port.h.
//   std::vector<string> universal_terse_print_tuple_fields_to_strings(
//       const Tuple& value);
//
// Known limitation:
//
// The print primitives print the elements of an STL-style container
// using the compiler-inferred type of *iter where iter is a
// const_iterator of the container.  When const_iterator is an input
// iterator but not a forward iterator, this inferred type may not
// match value_type, and the print output may be incorrect.  In
// practice, this is rarely a problem as for most containers
// const_iterator is a forward iterator.  We'll fix this if there's an
// actual need for it.  Note that this fix cannot rely on value_type
// being defined as many user-defined container types don't have
// value_type.

// IWYU pragma: private, include "gtest/gtest.h"
// IWYU pragma: friend gtest/.*
// IWYU pragma: friend gmock/.*

// Definitions in the internal* namespaces are subject to change without notice.
// DO NOT USE THEM IN USER CODE!

/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn universal_print_bool(value: bool, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_bool(value, os);
}

pub unsafe fn universal_print_i8(value: i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_i8(value, os);
}

pub unsafe fn universal_print_f64(value: f64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_f64(value, os);
}

pub unsafe fn universal_print_f32(value: f32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_f32(value, os);
}

pub unsafe fn universal_print_mutrtcvoid(value: *const *mut rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_mutrtcvoid(value, os);
}

pub unsafe fn universal_print_f64_optional(value: *const optional<f64>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinterOptional::<optional<f64>>::print_f64(value, os);
}

pub unsafe fn universal_print_string(value: *const string, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_string(value, os);
}

pub unsafe fn universal_print_wstring(value: *const wstring, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_wstring(value, os);
}

pub unsafe fn universal_print_void(value: *mut rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::print_void_2(value, os);
}

pub unsafe fn print_to_string_bool(ret: *mut string, value: *const bool) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_bool(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_i8(ret: *mut string, value: *const i8) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_i8(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_f64(ret: *mut string, value: *const f64) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_f64(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_f32(ret: *mut string, value: *const f32) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_f32(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_mutrtcvoid(ret: *mut string, value: *const *mut rt::c_void) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_mutrtcvoid(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_f64_optional(ret: *mut string, value: *const optional<f64>) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_f64_optional(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str(ret, ss);
}

pub unsafe fn print_to_string_void(ret: *mut string, value: *const *mut rt::c_void) {
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::print_void_2(*value, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
    stringstream::str(ret, ss);
}
