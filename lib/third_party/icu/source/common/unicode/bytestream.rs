// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
// Copyright (C) 2009-2012, International Business Machines
// Corporation and others. All Rights Reserved.
//
// Copyright 2007 Google Inc. All Rights Reserved.
// Author: sanjay@google.com (Sanjay Ghemawat)
//
// Abstract interface that consumes a sequence of bytes (ByteSink).
//
// Used so that we can write a single piece of code that can operate
// on a variety of output string types.
//
// Various implementations of this interface are provided:
//   ByteSink:
//      CheckedArrayByteSink    Write to a flat array, with bounds checking
//      StringByteSink          Write to an STL string
//
// From third_party/icu/source/common/unicode/bytestream.h

use crate::imports::{ByteSink_VTABLE, GetAppendBuffer, icu_78_Flush, icu_78_dtor_0db2e, op_delete};
use crate::lib::string::basic_string;

/// *
/// A ByteSink can be filled with bytes.
/// @stable ICU 4.2
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteSink {
    pub vptr: *const rt::Table,
}

impl ByteSink {
    /// *
    /// Default constructor.
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: (ByteSink_VTABLE.p() as *const usize).add(2) as *const rt::Table } }
}

/// *
/// Implementation of ByteSink that writes to a "string".
/// The StringClass is usually instantiated with a std::string or a std::u8string.
/// StringClass must have public member functions reserve(integer type), capacity(), length(), and
/// append(value type, integer type) with the same semantics as those of std::basic_string, and must
/// have an 8-bit value type.  If the value type is not char, it must be a public member type
/// StringClass::value_type.
/// @stable ICU 4.2
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringByteSink_string {
    pub base: ByteSink,
    pub dest_: *mut basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringByteSink_string_vtable {
    pub destroy: unsafe extern "C" fn(*mut StringByteSink_string),
    pub delete: unsafe extern "C" fn(*mut StringByteSink_string),
    pub Append: unsafe extern "C" fn(*mut StringByteSink_string, *const i8, i32),
    pub GetAppendBuffer: unsafe extern "C" fn(*mut StringByteSink_string, i32, i32, *mut i8, i32, *mut i32) -> *mut i8,
    pub Flush: unsafe extern "C" fn(*mut StringByteSink_string),
}

impl rt::Destroy for StringByteSink_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringByteSink_string) { StringByteSink_string::dtor(this) }
}

unsafe extern "C" fn StringByteSink_string_VTABLE_0(p0: *mut StringByteSink_string) { StringByteSink_string::dtor(p0) }
unsafe extern "C" fn StringByteSink_string_VTABLE_1(p0: *mut StringByteSink_string) {
    StringByteSink_string::dtor(p0);
    op_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StringByteSink_string_VTABLE_2(p0: *mut StringByteSink_string, p1: *const i8, p2: i32) {
    StringByteSink_string::Append(p0, p1, p2)
}
unsafe extern "C" fn StringByteSink_string_VTABLE_3(
    p0: *mut StringByteSink_string,
    p1: i32,
    p2: i32,
    p3: *mut i8,
    p4: i32,
    p5: *mut i32,
) -> *mut i8 {
    GetAppendBuffer(p0 as *mut ByteSink, p1, p2, p3, p4, p5)
}
unsafe extern "C" fn StringByteSink_string_VTABLE_4(p0: *mut StringByteSink_string) {
    icu_78_Flush(p0 as *mut ByteSink)
}
pub static StringByteSink_string_VTABLE: rt::Const<(rt::VTable<StringByteSink_string_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringByteSink_string_vtable {
            destroy: StringByteSink_string_VTABLE_0,
            delete: StringByteSink_string_VTABLE_1,
            Append: StringByteSink_string_VTABLE_2,
            GetAppendBuffer: StringByteSink_string_VTABLE_3,
            Flush: StringByteSink_string_VTABLE_4,
        },
    },));

impl StringByteSink_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { icu_78_dtor_0db2e(this as *mut ByteSink); }

    /// *
    /// Constructs a ByteSink that will append bytes to the dest string.
    /// @param dest pointer to string object to append to
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new(dest: *mut basic_string<i8>) -> Self {
        let mut this = Self { base: ByteSink::new(), dest_: dest };
        this.base.vptr = &raw const StringByteSink_string_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// *
    /// Constructs a ByteSink that reserves append capacity and will append bytes to the dest string.
    ///
    /// @param dest pointer to string object to append to
    /// @param initialAppendCapacity capacity beyond dest->length() to be reserve()d
    /// @stable ICU 60
    #[inline]
    pub unsafe fn new_i32(dest: *mut basic_string<i8>, initialAppendCapacity: i32) -> Self {
        let mut this = Self { base: ByteSink::new(), dest_: dest };
        this.base.vptr = &raw const StringByteSink_string_VTABLE.0.0.slots as *const rt::Table;
        if initialAppendCapacity > 0
            && initialAppendCapacity as u32 as usize
                > <basic_string<i8>>::__Cr_capacity_const_ace72(dest)
                    .wrapping_sub(<basic_string<i8>>::__Cr_length_const_f9999(dest))
        {
            <basic_string<i8>>::__Cr_reserve_usize_7eeac(
                dest,
                <basic_string<i8>>::__Cr_length_const_f9999(dest).wrapping_add(initialAppendCapacity as usize),
            );
        }
        this
    }

    /// *
    /// Append "bytes[0,n-1]" to this.
    /// @param data the pointer to the bytes
    /// @param n the number of bytes; must be non-negative
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn Append(this: *mut Self, data: *const i8, n: i32) {
        <basic_string<i8>>::append_i8_ptr_usize((*this).dest_, data, n as usize);
    }
}
