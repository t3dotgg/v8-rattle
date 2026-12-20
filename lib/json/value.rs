// Copyright 2007-2010 Baptiste Lepilleur and The JsonCpp Authors
// Distributed under MIT license, or public domain if desired and
// recognized in your jurisdiction.
// See file LICENSE for detail or copy at http://jsoncpp.sourceforge.net/LICENSE
//
// From third_party/jsoncpp/source/include/json/value.h

use crate::imports::Json_dtor_2e845;
use crate::lib::__memory::unique_ptr::unique_ptr_array_string_3;
use crate::test_::unittests::copies::lib::map::map_CZString_Value;

/// * \brief Type of the value held by a Value object.
pub type ValueType = u32;
/// < 'null' value
pub const nullValue: ValueType = 0;
/// < signed integer value
pub const intValue: ValueType = 1;
/// < unsigned integer value
pub const uintValue: ValueType = 2;
/// < double value
pub const realValue: ValueType = 3;
/// < UTF-8 string value
pub const stringValue: ValueType = 4;
/// < bool value
pub const booleanValue: ValueType = 5;
/// < array value (ordered list)
pub const arrayValue: ValueType = 6;
/// < object value (collection of name/value pairs).
pub const objectValue: ValueType = 7;

/// * \brief Represents a <a HREF="http://www.json.org">JSON</a> value.
///
/// This class is a discriminated union wrapper that can represents a:
/// - signed integer [range: Value::minInt - Value::maxInt]
/// - unsigned integer (range: 0 - Value::maxUInt)
/// - double
/// - UTF-8 string
/// - boolean
/// - 'null'
/// - an ordered list of Value
/// - collection of name/value pairs (javascript object)
///
/// The type of the held value is represented by a #ValueType and
/// can be obtained using type().
///
/// Values of an #objectValue or #arrayValue can be accessed using operator[]()
/// methods.
/// Non-const methods will automatically create the a #nullValue element
/// if it does not exist.
/// The sequence of an #arrayValue will be automatically resized and initialized
/// with #nullValue. resize() can be used to enlarge or truncate an #arrayValue.
///
/// The get() methods can be used to obtain default value in the case the
/// required element does not exist.
///
/// It is possible to iterate over the list of member keys of an object using
/// the getMemberNames() method.
///
/// \note #Value string-length fit in size_t, but keys must be < 2^30.
/// (The reason is an implementation detail.) A #CharReader will raise an
/// exception if a bound is exceeded to avoid security holes in your app,
/// but the Value API does *not* check bounds. That is the responsibility
/// of the caller.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    // struct MemberNamesTransform
    // {
    //   typedef const char *result_type;
    //   const char *operator()( const CZString &name ) const
    //   {
    //      return name.c_str();
    //   }
    // };
    pub value_: Value_ValueHolder,
    pub bits_: Value_Struct,
    pub comments_: Value_Comments,
    /// [start, limit) byte offsets in the source JSON text from which this Value
    /// was extracted.
    pub start_: isize,
    pub limit_: isize,
}

impl rt::Destroy for Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Value) { Json_dtor_2e845(this) }
}

// Workaround for bug in the NVIDIAs CUDA 9.1 nvcc compiler
// when using gcc and clang backend compilers.  CZString
// cannot be defined as private.  See issue #486

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_CZString {
    /// actually, a prefixed string, unless policy is noDup
    pub cstr_: *const i8,
    pub index_: u32,
}

impl Value_CZString {
    #[inline(always)]
    pub unsafe fn storage_(&self) -> *mut Value_CZString_StringStorage {
        &raw const self.index_ as *mut Value_CZString_StringStorage
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_CZString_StringStorage {
    pub bits: u32,
}

impl Value_CZString_StringStorage {
    #[inline(always)]
    pub unsafe fn policy_(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 2) as u32 }

    #[inline(always)]
    pub unsafe fn set_policy_(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 2, value as u32) }

    /// 1GB max
    #[inline(always)]
    pub unsafe fn length_(&self) -> u32 { rt::bits_get(&raw const self.bits, 2, 30) as u32 }

    #[inline(always)]
    pub unsafe fn set_length_(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 2, 30, value as u32) }
}

// struct MemberNamesTransform
// {
//   typedef const char *result_type;
//   const char *operator()( const CZString &name ) const
//   {
//      return name.c_str();
//   }
// };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_ValueHolder {
    pub int_: isize,
}

impl Value_ValueHolder {
    #[inline(always)]
    pub unsafe fn uint_(&self) -> *mut usize { &raw const self.int_ as *mut usize }

    #[inline(always)]
    pub unsafe fn real_(&self) -> *mut f64 { &raw const self.int_ as *mut f64 }

    #[inline(always)]
    pub unsafe fn bool_(&self) -> *mut bool { &raw const self.int_ as *mut bool }

    /// if allocated_, ptr to { unsigned, char[] }.
    #[inline(always)]
    pub unsafe fn string_(&self) -> *mut *mut i8 { &raw const self.int_ as *mut *mut i8 }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut *mut map_CZString_Value { &raw const self.int_ as *mut *mut map_CZString_Value }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Value_Struct {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl Value_Struct {
    /// Really a ValueType, but types should agree for bitfield packing.
    #[inline(always)]
    pub unsafe fn value_type_(&self) -> u32 { rt::bits_get(&raw const self.bits_0, 0, 8) as u32 }

    #[inline(always)]
    pub unsafe fn set_value_type_(&mut self, value: u32) { rt::bits_set(&raw mut self.bits_0, 0, 8, value as u8) }

    /// Unless allocated_, string_ must be null-terminated.
    #[inline(always)]
    pub unsafe fn allocated_(&self) -> u32 { rt::bits_get(&raw const self.bits_1, 0, 1) as u32 }

    #[inline(always)]
    pub unsafe fn set_allocated_(&mut self, value: u32) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_Comments {
    pub ptr_: unique_ptr_array_string_3,
}
