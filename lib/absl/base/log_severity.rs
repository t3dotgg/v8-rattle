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
// From third_party/abseil-cpp/absl/base/log_severity.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// absl::LogSeverity
///
/// Four severity levels are defined. Logging APIs should terminate the program
/// when a message is logged at severity `kFatal`; the other levels have no
/// special semantics.
///
/// Values other than the four defined levels (e.g. produced by `static_cast`)
/// are valid, but their semantics when passed to a function, macro, or flag
/// depend on the function, macro, or flag. The usual behavior is to normalize
/// such values to a defined severity level, however in some cases values other
/// than the defined levels are useful for comparison.
///
/// Example:
///
///   // Effectively disables all logging:
///   SetMinLogLevel(static_cast<absl::LogSeverity>(100));
///
/// Abseil flags may be defined with type `LogSeverity`. Dependency layering
/// constraints require that the `AbslParseFlag()` overload be declared and
/// defined in the flags library itself rather than here. The `AbslUnparseFlag()`
/// overload is defined there as well for consistency.
///
/// absl::LogSeverity Flag String Representation
///
/// An `absl::LogSeverity` has a string representation used for parsing
/// command-line flags based on the enumerator name (e.g. `kFatal`) or
/// its unprefixed name (without the `k`) in any case-insensitive form. (E.g.
/// "FATAL", "fatal" or "Fatal" are all valid.) Unparsing such flags produces an
/// unprefixed string representation in all caps (e.g. "FATAL") or an integer.
///
/// Additionally, the parser accepts arbitrary integers (as if the type were
/// `int`).
///
/// Examples:
///
///   --my_log_level=kInfo
///   --my_log_level=INFO
///   --my_log_level=info
///   --my_log_level=0
///
/// `DFATAL` and `LOG_DEBUG_FATAL` are similarly accepted.
///
/// Unparsing a flag produces the same result as `absl::LogSeverityName()` for
/// the standard levels and a base-ten integer otherwise.
pub type LogSeverity = i32;
pub mod log_severity {
    pub const INFO: i32 = 0;
    pub const WARNING: i32 = 1;
    pub const ERROR: i32 = 2;
    pub const FATAL: i32 = 3;
}

// `absl::LOG_DEBUG_FATAL` equals `absl::LogSeverity::FATAL` in debug builds
// (i.e. when `NDEBUG` is not defined) and `absl::LogSeverity::kError`
// otherwise.  Avoid ODR-using this variable as it has internal linkage and thus
// distinct storage in different TUs.

pub const LOG_DEBUG_FATAL: LogSeverity = log_severity::ERROR;
