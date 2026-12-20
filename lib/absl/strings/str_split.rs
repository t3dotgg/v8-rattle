//
// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: str_split.h
// -----------------------------------------------------------------------------
//
// This file contains functions for splitting strings. It defines the main
// `StrSplit()` function, several delimiters for determining the boundaries on
// which to split the string, and predicates for filtering delimited results.
// `StrSplit()` adapts the returned collection to the type specified by the
// caller.
//
// Example:
//
//   // Splits the given string on commas. Returns the results in a
//   // vector of strings.
//   std::vector<std::string> v = absl::StrSplit("a,b,c", ',');
//   // Can also use ","
//   // v[0] == "a", v[1] == "b", v[2] == "c"
//
// See StrSplit() below for more information.
//
// From third_party/abseil-cpp/absl/strings/str_split.h

use crate::lib::absl::strings::internal::str_split_internal::{ConvertibleToStringView, Splitter};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

/// ByChar
///
/// A single character delimiter. `ByChar` is functionally equivalent to a
/// 1-char string within a `ByString` delimiter, but slightly more efficient.
///
/// Example:
///
///   // Because a char literal is converted to a absl::ByChar,
///   // the following two splits are equivalent.
///   std::vector<std::string> v1 = absl::str_split("a,b,c", ',');
///   using absl::ByChar;
///   std::vector<std::string> v2 = absl::str_split("a,b,c", ByChar(','));
///   // v[0] == "a", v[1] == "b", v[2] == "c"
///
/// `ByChar` is also the default delimiter if a single character is given
/// as the delimiter to `str_split()`. For example, the following calls are
/// equivalent:
///
///   std::vector<std::string> v = absl::str_split("a-b", '-');
///
///   using absl::ByChar;
///   std::vector<std::string> v = absl::str_split("a-b", ByChar('-'));
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByChar {
    pub c: i8,
}

impl ByChar {
    #[inline]
    pub unsafe fn new(c: i8) -> Self { Self { c } }
}

// ------------------------------------------------------------------------------
// Predicates
// ------------------------------------------------------------------------------
//
// Predicates filter the results of a `str_split()` by determining whether or not
// a resultant element is included in the result set. A predicate may be passed
// as an optional third argument to the `str_split()` function.
//
// Predicates are unary functions (or functors) that take a single
// `absl::string_view` argument and return a bool indicating whether the
// argument should be included (`true`) or excluded (`false`).
//
// Predicates are useful when filtering out empty substrings. By default, empty
// substrings may be returned by `str_split()`, which is similar to the way split
// functions work in other programming languages.

/// AllowEmpty()
///
/// Always returns `true`, indicating that all strings--including empty
/// strings--should be included in the split output. This predicate is not
/// strictly needed because this is the default behavior of `str_split()`;
/// however, it might be useful at some call sites to make the intent explicit.
///
/// Example:
///
///  std::vector<std::string> v = absl::str_split(" a , ,,b,", ',', AllowEmpty());
///
///  // v[0] == " a ", v[1] == " ", v[2] == "", v[3] = "b", v[4] == ""
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowEmpty {
    pub _empty: u8,
}

impl AllowEmpty {
    #[inline]
    pub unsafe fn call(self, p1: basic_string_view<i8, CharTraitsI8>) -> bool { true }
}

// ------------------------------------------------------------------------------
//                                  str_split()
// ------------------------------------------------------------------------------

/// str_split()
///
/// Splits a string into a sequence of substrings identified by `Delimiter`. The
/// input is processed sequentially from beginning to end, and each resulting
/// substring is filtered by an optional `Predicate` before inclusion in the
/// result set. `str_split()` returns a lazy range that preserves the substrings
/// original order and is convertible to the collection type specified by the
/// caller.
///
/// Optionally, you may pass a `Predicate` to `str_split()` indicating whether to
/// include or exclude the resulting element within the final result set. (See
/// the overviews for Delimiters and Predicates above.)
///
/// Example:
///
///   std::vector<std::string> v = absl::str_split("a,b,c,d", ',');
///   // v[0] == "a", v[1] == "b", v[2] == "c", v[3] == "d"
///
/// You can also provide an explicit `Delimiter` object:
///
/// Example:
///
///   using absl::ByAnyChar;
///   std::vector<std::string> v = absl::str_split("a,b=c", ByAnyChar(",="));
///   // v[0] == "a", v[1] == "b", v[2] == "c"
///
/// See above for more information on delimiters.
///
/// By default, empty strings are included in the result set. You can optionally
/// include a third `Predicate` argument to apply a test for whether the
/// resultant element should be included in the result set:
///
/// Example:
///
///   std::vector<std::string> v = absl::str_split(" a , ,,b,",
///                                               ',', skip_whitespace());
///   // v[0] == " a ", v[1] == "b"
///
/// See above for more information on predicates.
///
/// ------------------------------------------------------------------------------
/// str_split() Return Types
/// ------------------------------------------------------------------------------
///
/// The `str_split()` function adapts the returned collection to the collection
/// specified by the caller (e.g. `std::vector` above). The returned collections
/// may contain `std::string`, `absl::string_view` (in which case the original
/// string being split must ensure that it outlives the collection), or any
/// object that can be explicitly created from an `absl::string_view`. This
/// behavior works for:
///
/// 1) All standard STL containers including `std::vector`, `std::list`,
///    `std::deque`, `std::set`, `std::multiset`, `std::map`, and
///    `std::multimap`.
/// 2) `std::pair` (which is not actually a container). See below.
/// 3) `std::array`, which is a container but has different behavior due to its
///    fixed size. See below.
///
/// Example:
///
///   // The results are returned as `absl::string_view` objects. Note that we
///   // have to ensure that the input string outlives any results.
///   std::vector<absl::string_view> v = absl::str_split("a,b,c", ',');
///
///   // Stores results in a std::set<std::string>, which also performs
///   // de-duplication and orders the elements in ascending order.
///   std::set<std::string> a = absl::str_split("b,a,c,a,b", ',');
///   // a[0] == "a", a[1] == "b", a[2] == "c"
///
///   // `str_split()` can be used within a range-based for-loop, in which case
///   // each element will be of type `absl::string_view`. The elements will
///   // returned in the order in which they appear in the original string
///   // without any other transformation, e.g. no de-duplication is performed.
///   std::vector<std::string> v;
///   for (const auto sv : absl::str_split("a,b,c", ',')) {
///     if (sv != "b") v.emplace_back(sv);
///   }
///   // v[0] == "a", v[1] == "c"
///
///   // Stores results in a map. The map implementation assumes that the input
///   // is provided as a series of key/value pairs. For example, the 0th element
///   // resulting from the split will be stored as a key to the 1st element. If
///   // an odd number of elements are resolved, the last element is paired with
///   // a default-constructed value (e.g., empty string).
///   std::map<std::string, std::string> m = absl::str_split("a,b,c", ',');
///   // m["a"] == "b", m["c"] == ""     // last component value equals ""
///
/// Splitting to `std::pair` is an interesting case because it can hold only two
/// elements and is not a collection type. When splitting to a `std::pair` the
/// first two split strings become the `std::pair` `.first` and `.second`
/// members, respectively. The remaining split substrings are discarded. If there
/// are less than two split substrings, the empty string is used for the
/// corresponding `std::pair` member.
///
/// Example:
///
///   // Stores first two split strings as the members in a std::pair.
///   std::pair<std::string, std::string> p = absl::str_split("a,b,c", ',');
///   // p.first == "a", p.second == "b"       // "c" is omitted.
///
///
/// Splitting to `std::array` is similar to splitting to `std::pair`, but for
/// N elements instead of two; missing elements are filled with the empty string
/// and extra elements are discarded.
///
/// Examples:
///
///   // Stores first two split strings as the elements in a std::array.
///   std::array<std::string, 2> a = absl::str_split("a,b,c", ',');
///   // a[0] == "a", a[1] == "b"   // "c" is omitted.
///
///   // The second element is empty.
///   std::array<std::string, 2> a = absl::str_split("a,", ',');
///   // a[0] == "a", a[1] == ""
///
/// The `str_split()` function can be used multiple times to perform more
/// complicated splitting logic, such as intelligently parsing key-value pairs.
///
/// Example:
///
///   // The input string "a=b=c,d=e,f=,g" becomes
///   // { "a" => "b=c", "d" => "e", "f" => "", "g" => "" }
///   std::map<std::string, std::string> m;
///   for (absl::string_view sp : absl::str_split("a=b=c,d=e,f=,g", ',')) {
///     m.insert(absl::str_split(sp, absl::MaxSplits('=', 1)));
///   }
///   EXPECT_EQ("b=c", m.find("a")->second);
///   EXPECT_EQ("e", m.find("d")->second);
///   EXPECT_EQ("", m.find("f")->second);
///   EXPECT_EQ("", m.find("g")->second);
///
/// WARNING: Due to a legacy bug that is maintained for backward compatibility,
/// splitting the following empty string_views produces different results:
///
///   absl::str_split(absl::string_view(""), '-');  // {""}
///   absl::str_split(absl::string_view(), '-');    // {}, but should be {""}
///
/// Try not to depend on this distinction because the bug may one day be fixed.
pub unsafe fn str_split(text: ConvertibleToStringView, d: i8) -> Splitter {
    Splitter::new(text.value(), ByChar::new(d), rt::zeroed!(AllowEmpty))
}
