// Copyright 2007-2010 Baptiste Lepilleur and The JsonCpp Authors
// Distributed under MIT license, or public domain if desired and
// recognized in your jurisdiction.
// See file LICENSE for detail or copy at http://jsoncpp.sourceforge.net/LICENSE
//
// From third_party/jsoncpp/source/include/json/reader.h

use crate::imports::Json_dtor_17501;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Impl_1c7c5;
use crate::lib::json::value::Value;
use crate::lib::string::basic_string;

/// * Interface for reading JSON from a char array.
/// CharReader
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharReader_vtable {
    pub destroy: unsafe extern "C" fn(*mut CharReader),
    pub delete: unsafe extern "C" fn(*mut CharReader),
    pub parse: unsafe extern "C" fn(*mut CharReader, *const i8, *const i8, *mut Value, *mut basic_string<i8>) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharReader {
    pub vptr: *const rt::Table,
    pub _impl: __Cr_unique_ptr_Impl_1c7c5,
}

/// Factory
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharReader_Factory {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharReader_Impl {
    pub vptr: *const rt::Table,
}

/// * \brief Build a CharReader implementation.
///
/// Usage:
///  \code
///  using namespace Json;
///  CharReaderBuilder builder;
///  builder["collectComments"] = false;
///  Value value;
///  String errs;
///  bool ok = parseFromStream(builder, std::cin, &value, &errs);
///  \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharReaderBuilder {
    pub base: CharReader_Factory,
    /// Note: We use a Json::Value so that we can add data-members to this class
    /// without a major version bump.
    /// * Configuration of this builder.
    /// These are case-sensitive.
    /// Available settings (case-sensitive):
    /// - `"collectComments": false or true`
    ///  - true to collect comment and allow writing them back during
    ///    serialization, false to discard comments.  This parameter is ignored
    ///    if allowComments is false.
    /// - `"allowComments": false or true`
    ///  - true if comments are allowed.
    /// - `"allowTrailingCommas": false or true`
    ///  - true if trailing commas in objects and arrays are allowed.
    /// - `"strictRoot": false or true`
    ///  - true if root must be either an array or an object value
    /// - `"allowDroppedNullPlaceholders": false or true`
    ///  - true if dropped null placeholders are allowed. (See
    ///    StreamWriterBuilder.)
    /// - `"allowNumericKeys": false or true`
    ///  - true if numeric object keys are allowed.
    /// - `"allowSingleQuotes": false or true`
    ///  - true if '' are allowed for strings (both keys and values)
    /// - `"stackLimit": integer`
    ///  - Exceeding stackLimit (recursive depth of `readValue()`) will cause an
    ///    exception.
    ///  - This is a security issue (seg-faults caused by deeply nested JSON), so
    ///    the default is low.
    /// - `"failIfExtra": false or true`
    ///  - If true, `parse()` returns false when extra non-whitespace trails the
    ///    JSON value in the input string.
    /// - `"rejectDupKeys": false or true`
    ///  - If true, `parse()` returns false when a key is duplicated within an
    ///    object.
    /// - `"allowSpecialFloats": false or true`
    ///  - If true, special float values (NaNs and infinities) are allowed and
    ///    their values are lossfree restorable.
    /// - `"skipBom": false or true`
    ///  - If true, if the input starts with the Unicode byte order mark (BOM),
    ///    it is skipped.
    ///
    /// You can examine `settings_` yourself to see the defaults. You can also
    /// write and read them just like any JSON Value.
    /// \sa setDefaults()
    pub settings_: Value,
}

impl rt::Destroy for CharReaderBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CharReaderBuilder) { Json_dtor_17501(this) }
}
