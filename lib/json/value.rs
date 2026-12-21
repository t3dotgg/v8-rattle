// Copyright 2007-2010 Baptiste Lepilleur and The JsonCpp Authors
// Distributed under MIT license, or public domain if desired and
// recognized in your jurisdiction.
// See file LICENSE for detail or copy at http://jsoncpp.sourceforge.net/LICENSE
//
// From third_party/jsoncpp/source/include/json/value.h

use crate::imports::dispose_33;
use crate::lib::memory::UniquePtrStringArray;
use crate::test_::unittests::copies::lib::map::MapValueCZString;
use rt::{Place as _, Ptr, Text as _};

/// \brief Type of the value held by a Value object.
pub type ValueType = u32;
/// < 'null' value
pub const NULL_VALUE: ValueType = 0;
/// < signed integer value
pub const INT_VALUE: ValueType = 1;
/// < unsigned integer value
pub const UINT_VALUE: ValueType = 2;
/// < double value
pub const REAL_VALUE: ValueType = 3;
/// < UTF-8 string value
pub const STRING_VALUE: ValueType = 4;
/// < bool value
pub const BOOLEAN_VALUE: ValueType = 5;
/// < array value (ordered list)
pub const ARRAY_VALUE: ValueType = 6;
/// < object value (collection of name/value pairs).
pub const OBJECT_VALUE: ValueType = 7;

/// \brief Represents a <a HREF="http://www.json.org">JSON</a> value.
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
    pub value: ValueHolder,
    pub bits: ValueStruct,
    pub comments: ValueComments,
    /// [start, limit) byte offsets in the source JSON text from which this Value
    /// was extracted.
    pub start: isize,
    pub limit: isize,
}

// Workaround for bug in the NVIDIAs CUDA 9.1 nvcc compiler
// when using gcc and clang backend compilers.  CZString
// cannot be defined as private.  See issue #486

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CZString {
    /// actually, a prefixed string, unless policy is noDup
    pub cstr: Ptr<i8>,
    pub index: u32,
}

impl CZString {
    #[inline(always)]
    pub unsafe fn storage(&self) -> Ptr<StringStorage> { Ptr::new(&raw const self.index as *mut StringStorage) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringStorage {
    pub bits: u32,
}

impl StringStorage {
    #[inline(always)]
    pub unsafe fn policy(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 2) as u32 }

    #[inline(always)]
    pub unsafe fn set_policy(&self, value: u32) { rt::bits_set((&raw const self.bits).cast_mut(), 0, 2, value as u32) }

    /// 1GB max
    #[inline(always)]
    pub unsafe fn length(&self) -> u32 { rt::bits_get(&raw const self.bits, 2, 30) as u32 }

    #[inline(always)]
    pub unsafe fn set_length(&self, value: u32) { rt::bits_set((&raw const self.bits).cast_mut(), 2, 30, value as u32) }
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
pub struct ValueHolder {
    pub int: isize,
}

impl ValueHolder {
    #[inline(always)]
    pub unsafe fn uint(&self) -> Ptr<usize> { Ptr::new(&raw const self.int as *mut usize) }

    #[inline(always)]
    pub unsafe fn real(&self) -> Ptr<f64> { Ptr::new(&raw const self.int as *mut f64) }

    #[inline(always)]
    pub unsafe fn bool_(&self) -> Ptr<bool> { Ptr::new(&raw const self.int as *mut bool) }

    /// if allocated, ptr to { unsigned, char[] }.
    #[inline(always)]
    pub unsafe fn string(&self) -> Ptr<Ptr<i8>> { Ptr::new(&raw const self.int as *mut Ptr<i8>) }

    #[inline(always)]
    pub unsafe fn map(&self) -> Ptr<Ptr<MapValueCZString>> {
        Ptr::new(&raw const self.int as *mut Ptr<MapValueCZString>)
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ValueStruct {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl ValueStruct {
    /// Really a ValueType, but types should agree for bitfield packing.
    #[inline(always)]
    pub unsafe fn value_type(&self) -> u32 { rt::bits_get(&raw const self.bits_0, 0, 8) as u32 }

    #[inline(always)]
    pub unsafe fn set_value_type(&self, value: u32) {
        rt::bits_set((&raw const self.bits_0).cast_mut(), 0, 8, value as u8)
    }

    /// Unless allocated, string must be null-terminated.
    #[inline(always)]
    pub unsafe fn allocated(&self) -> u32 { rt::bits_get(&raw const self.bits_1, 0, 1) as u32 }

    #[inline(always)]
    pub unsafe fn set_allocated(&self, value: u32) {
        rt::bits_set((&raw const self.bits_1).cast_mut(), 0, 1, value as u8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueComments {
    pub ptr: UniquePtrStringArray,
}

impl rt::Destroy for Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Value) { dispose_33(this) }
}
