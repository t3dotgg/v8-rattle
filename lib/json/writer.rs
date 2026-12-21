// Copyright 2007-2010 Baptiste Lepilleur and The JsonCpp Authors
// Distributed under MIT license, or public domain if desired and
// recognized in your jurisdiction.
// See file LICENSE for detail or copy at http://jsoncpp.sourceforge.net/LICENSE
//
// From third_party/jsoncpp/source/include/json/writer.h

use crate::imports::dispose_34;
use crate::lib::json::value::Value;
use rt::{Place as _, Ptr, Text as _};

/// \brief A simple abstract factory.
/// Factory
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamWriterFactory {
    pub vptr: Ptr<rt::Table>,
}

/// \brief Build a StreamWriter implementation.
///
/// Usage:
///  \code
///  using namespace Json;
///  Value value = ...;
///  StreamWriterBuilder builder;
///  builder["commentStyle"] = "None";
///  builder["indentation"] = "   ";  // or whatever you like
///  std::unique_ptr<Json::StreamWriter> writer(
///     builder.newStreamWriter());
///  writer->write(value, &std::cout);
///  std::cout << std::endl;  // add lf and flush
///  \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamWriterBuilder {
    pub base: StreamWriterFactory,
    /// Note: We use a Json::Value so that we can add data-members to this class
    /// without a major version bump.
    /// Configuration of this builder.
    /// Available settings (case-sensitive):
    /// - "commentStyle": "None" or "All"
    /// - "indentation":  "<anything>".
    /// - Setting this to an empty string also omits newline characters.
    /// - "enableYAMLCompatibility": false or true
    /// - slightly change the whitespace around colons
    /// - "dropNullPlaceholders": false or true
    /// - Drop the "null" string from the writer's output for nullValues.
    ///   Strictly speaking, this is not valid JSON. But when the output is being
    ///   fed to a browser's JavaScript, it makes for smaller output and the
    ///   browser can handle the output just fine.
    /// - "useSpecialFloats": false or true
    /// - If true, outputs non-finite floating point values in the following way:
    ///   NaN values as "NaN", positive infinity as "Infinity", and negative
    /// infinity as "-Infinity".
    /// - "precision": int
    /// - Number of precision digits for formatting of real values.
    /// - "precisionType": "significant"(default) or "decimal"
    /// - Type of precision for formatting of real values.
    /// - "emitUTF8": false or true
    /// - If true, outputs raw UTF8 strings instead of escaping them.
    ///
    /// You can examine `settings` yourself
    /// to see the defaults. You can also write and read them just like any
    /// JSON Value.
    /// \sa setDefaults()
    pub settings: Value,
}

rt::derives!(StreamWriterBuilder, base: StreamWriterFactory);

impl rt::Destroy for StreamWriterBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamWriterBuilder) { dispose_34(this) }
}
