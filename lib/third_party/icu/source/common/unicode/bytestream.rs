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

use crate::imports::{byte_sink_vtable, destroy_5, flush_2, get_append_buffer, operator_delete};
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
    pub unsafe fn new() -> Self { Self { vptr: (byte_sink_vtable.p() as *const usize).add(2) as *const rt::Table } }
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
pub struct StringByteSink {
    pub base: ByteSink,
    pub dest: *mut basic_string<i8>,
}

impl StringByteSink {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { destroy_5(this as *mut ByteSink); }

    /// *
    /// Constructs a ByteSink that will append bytes to the dest string.
    /// @param dest pointer to string object to append to
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new(dest: *mut basic_string<i8>) -> Self {
        let mut this = Self { base: ByteSink::new(), dest };
        this.base.vptr = &raw const STRING_BYTE_SINK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// *
    /// Constructs a ByteSink that reserves append capacity and will append bytes to the dest string.
    ///
    /// @param dest pointer to string object to append to
    /// @param initialAppendCapacity capacity beyond dest->length() to be reserve()d
    /// @stable ICU 60
    #[inline]
    pub unsafe fn with_initial_append_capacity(dest: *mut basic_string<i8>, initial_append_capacity: i32) -> Self {
        let mut this = Self { base: ByteSink::new(), dest };
        this.base.vptr = &raw const STRING_BYTE_SINK_VTABLE.0.0.slots as *const rt::Table;
        if initial_append_capacity > 0
            && initial_append_capacity as u32 as usize
                > <basic_string<i8>>::capacity::<{ <basic_string<i8>>::MIN_CAP }>(dest)
                    .wrapping_sub(<basic_string<i8>>::length(dest))
        {
            <basic_string<i8>>::reserve(
                dest,
                <basic_string<i8>>::length(dest).wrapping_add(initial_append_capacity as usize),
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
    pub unsafe fn append(this: *mut Self, data: *const i8, n: i32) {
        <basic_string<i8>>::append_with_n((*this).dest, data, n as usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringByteSinkVtable {
    pub destroy: unsafe extern "C" fn(*mut StringByteSink),
    pub delete: unsafe extern "C" fn(*mut StringByteSink),
    pub append: unsafe extern "C" fn(*mut StringByteSink, *const i8, i32),
    pub get_append_buffer: unsafe extern "C" fn(*mut StringByteSink, i32, i32, *mut i8, i32, *mut i32) -> *mut i8,
    pub flush: unsafe extern "C" fn(*mut StringByteSink),
}

impl rt::Destroy for StringByteSink {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringByteSink) { StringByteSink::destroy(this) }
}

unsafe extern "C" fn string_byte_sink_vtable_destroy(p0: *mut StringByteSink) { StringByteSink::destroy(p0) }
unsafe extern "C" fn string_byte_sink_vtable_delete(p0: *mut StringByteSink) {
    StringByteSink::destroy(p0);
    operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn string_byte_sink_vtable_append(p0: *mut StringByteSink, p1: *const i8, p2: i32) {
    StringByteSink::append(p0, p1, p2)
}
unsafe extern "C" fn string_byte_sink_vtable_get_append_buffer(
    p0: *mut StringByteSink,
    p1: i32,
    p2: i32,
    p3: *mut i8,
    p4: i32,
    p5: *mut i32,
) -> *mut i8 {
    get_append_buffer(p0 as *mut ByteSink, p1, p2, p3, p4, p5)
}
unsafe extern "C" fn string_byte_sink_vtable_flush(p0: *mut StringByteSink) { flush_2(p0 as *mut ByteSink) }
pub static STRING_BYTE_SINK_VTABLE: rt::Const<(rt::VTable<StringByteSinkVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringByteSinkVtable {
        destroy: string_byte_sink_vtable_destroy,
        delete: string_byte_sink_vtable_delete,
        append: string_byte_sink_vtable_append,
        get_append_buffer: string_byte_sink_vtable_get_append_buffer,
        flush: string_byte_sink_vtable_flush,
    },
},));
