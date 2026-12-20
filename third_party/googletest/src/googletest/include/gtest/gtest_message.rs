// Copyright 2005, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/gtest-message.h

use crate::lib::ostream;
use crate::lib::memory::UniquePtrStringstream;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::src::base::address_region::PrintOpcode;
use crate::src::handles::handles::PrintArrayType;
use rt::offset_of;

/// The Message class works like an ostream repeater.
///
/// Typical usage:
///
///   1. You stream a bunch of values to a Message object.
///      It will remember the text in a stringstream.
///   2. Then you stream the Message object to an ostream.
///      This causes the text in the Message to be streamed
///      to the ostream.
///
/// For example;
///
///   testing::Message foo;
///   foo << 1 << " != " << 2;
///   std::cout << foo;
///
/// will print "1 != 2".
///
/// Message is not intended to be inherited from.  In particular, its
/// destructor is not virtual.
///
/// Note that stringstream behaves differently in gcc and in MSVC.  You
/// can stream a NULL char pointer to it in the former, but not in the
/// latter (it causes an access violation if you do).  The Message
/// class hides this difference by treating a NULL char pointer as
/// "(null)".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    /// We'll hold the text streamed to this object here.
    pub ss: UniquePtrStringstream,
}

impl Message {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrStringstream::destroy::<(), (), ()>(&raw mut (*this).ss); }

    /// Copy constructor.
    #[inline]
    pub unsafe fn new_copy(msg: *const Self) -> Self {
        let p = rt::operator_new(size_of::<basic_stringstream>()) as *mut basic_stringstream;
        basic_stringstream::construct(p);
        let this = Self { ss: UniquePtrStringstream::with_p(p) };
        // NOLINT
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                (this.ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                {
                    Self::get_string(t.p(), msg);
                    t.live()
                },
            );
        }
        this
    }

    /// Streams a non-pointer value to this object. If building a version of
    /// GoogleTest with ABSL, this overload is only enabled if the value does not
    /// have an AbslStringify definition.
    #[inline]
    pub unsafe fn shl_2<T: Copy, U: Copy>(this: *mut Self, val: T) -> *mut Self
    where
        *mut basic_ostream: PrintArrayType<T, U>,
    {
        // Some libraries overload << for STL containers.  These
        // overloads are defined in the global namespace instead of ::std.
        //
        // C++'s symbol lookup rule (i.e. Koenig lookup) says that these
        // overloads are visible in either the std namespace or the global
        // namespace, but not other namespaces, including the testing
        // namespace which Google Test's Message class is in.
        //
        // To allow STL containers (and other types that has a << operator
        // defined in the global namespace) to be used in Google Test
        // assertions, testing::Message must access the custom << operator
        // from the global namespace.  With this using declaration,
        // overloads of << defined in the global namespace and those
        // visible via Koenig lookup are both exposed in this function.
        <*mut basic_ostream as PrintArrayType<T, U>>::print_array_type(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_i8_array<const N: usize>(this: *mut Self, val: *const [i8; N]) -> *mut Self {
        // Some libraries overload << for STL containers.  These
        // overloads are defined in the global namespace instead of ::std.
        //
        // C++'s symbol lookup rule (i.e. Koenig lookup) says that these
        // overloads are visible in either the std namespace or the global
        // namespace, but not other namespaces, including the testing
        // namespace which Google Test's Message class is in.
        //
        // To allow STL containers (and other types that has a << operator
        // defined in the global namespace) to be used in Google Test
        // assertions, testing::Message must access the custom << operator
        // from the global namespace.  With this using declaration,
        // overloads of << defined in the global namespace and those
        // visible via Koenig lookup are both exposed in this function.
        print_str(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, val: T) -> *mut Self
    where
        basic_ostream: ostream::Shl<T>,
    {
        // Some libraries overload << for STL containers.  These
        // overloads are defined in the global namespace instead of ::std.
        //
        // C++'s symbol lookup rule (i.e. Koenig lookup) says that these
        // overloads are visible in either the std namespace or the global
        // namespace, but not other namespaces, including the testing
        // namespace which Google Test's Message class is in.
        //
        // To allow STL containers (and other types that has a << operator
        // defined in the global namespace) to be used in Google Test
        // assertions, testing::Message must access the custom << operator
        // from the global namespace.  With this using declaration,
        // overloads of << defined in the global namespace and those
        // visible via Koenig lookup are both exposed in this function.
        <basic_ostream as ostream::Shl<T>>::shl(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy>(this: *mut Self, val: T) -> *mut Self
    where
        *mut basic_ostream: PrintOpcode<T>,
    {
        // Some libraries overload << for STL containers.  These
        // overloads are defined in the global namespace instead of ::std.
        //
        // C++'s symbol lookup rule (i.e. Koenig lookup) says that these
        // overloads are visible in either the std namespace or the global
        // namespace, but not other namespaces, including the testing
        // namespace which Google Test's Message class is in.
        //
        // To allow STL containers (and other types that has a << operator
        // defined in the global namespace) to be used in Google Test
        // assertions, testing::Message must access the custom << operator
        // from the global namespace.  With this using declaration,
        // overloads of << defined in the global namespace and those
        // visible via Koenig lookup are both exposed in this function.
        <*mut basic_ostream as PrintOpcode<T>>::print_opcode(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_string(this: *mut Self, val: *const basic_string<i8>) -> *mut Self {
        // Some libraries overload << for STL containers.  These
        // overloads are defined in the global namespace instead of ::std.
        //
        // C++'s symbol lookup rule (i.e. Koenig lookup) says that these
        // overloads are visible in either the std namespace or the global
        // namespace, but not other namespaces, including the testing
        // namespace which Google Test's Message class is in.
        //
        // To allow STL containers (and other types that has a << operator
        // defined in the global namespace) to be used in Google Test
        // assertions, testing::Message must access the custom << operator
        // from the global namespace.  With this using declaration,
        // overloads of << defined in the global namespace and those
        // visible via Koenig lookup are both exposed in this function.
        print_string(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    /// Streams a pointer value to this object.
    ///
    /// This function is an overload of the previous one.  When you
    /// stream a pointer to a Message, this definition will be used as it
    /// is more specialized.  (The C++ Standard, section
    /// [temp.func.order].)  If you stream a non-pointer, then the
    /// previous definition will be used.
    ///
    /// The reason for this overload is that streaming a NULL pointer to
    /// ostream is undefined behavior.  Depending on the compiler, you
    /// may get "0", "(nil)", "(null)", or an access violation.  To
    /// ensure consistent result across compilers, we always treat NULL
    /// as "(null)".
    #[inline]
    pub unsafe fn shl_i8_2(this: *mut Self, pointer: *mut i8) -> *mut Self {
        // NOLINT
        if pointer.is_null() {
            print_str(
                ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"(null)".as_ptr(),
            );
        } else {
            print_str(
                ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                pointer,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn shl_i8_const(this: *mut Self, pointer: *const i8) -> *mut Self {
        // NOLINT
        if pointer.is_null() {
            print_str(
                ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"(null)".as_ptr(),
            );
        } else {
            print_str(
                ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                pointer,
            );
        }
        this
    }

    /// Since the basic IO manipulators are overloaded for both narrow
    /// and wide streams, we have to provide this specialized definition
    /// of operator <<, even though its body is the same as the
    /// templatized version above.  Without this definition, streaming
    /// endl or other basic IO manipulators to Message will confuse the
    /// compiler.
    #[inline]
    pub unsafe fn shl_fn(
        this: *mut Self,
        val: Option<unsafe fn(*mut basic_ostream) -> *mut basic_ostream>,
    ) -> *mut Self {
        basic_ostream::shl(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    /// Instead of 1/0, we want to see true/false for bool values.
    #[inline]
    pub unsafe fn shl_bool(this: *mut Self, b: bool) -> *mut Self {
        Self::shl_i8_const(this, if b { c"true".as_ptr() } else { c"false".as_ptr() })
    }
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::destroy(this) }
}

pub trait Shl<T>: Sized {
    unsafe fn shl(this: *mut Message, val: *const T) -> *mut Message;
}

impl<const N: usize> Shl<[i8; N]> for Message {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, val: *const [i8; N]) -> *mut Self { Message::shl_i8_array::<N>(this, val) }
}

impl Shl<basic_string<i8>> for Message {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, val: *const basic_string<i8>) -> *mut Self { Message::shl_string(this, val) }
}

/// Streams a Message to an ostream.
#[inline]
pub unsafe fn print_message(os: *mut basic_ostream, sb: *const Message) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    Message::get_string(t.p(), sb);
    print_string(os, t.live())
}

impl PrintOpcode<*const Message> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, sb: *const Message) -> Self { print_message(os, sb) }
}

pub trait StreamableToString<T, T_2>: Sized {
    unsafe fn streamable_to_string(ret: *mut basic_string<i8>, streamable: *const T_2);
}

/// Converts a streamable value to an std::string.  A NULL pointer is
/// converted to "(null)".  When the input value is a ::string,
/// ::std::string, ::wstring, or ::std::wstring object, each NUL
/// character in it is replaced with "\\0".
pub unsafe fn streamable_to_string_i8(ret: *mut basic_string<i8>, streamable: *const *mut i8) {
    {
        rt::temp!(t, Message);
        Message::construct(t.p());
        Message::get_string(ret, Message::shl_i8_2(t.live(), *streamable));
    }
}

pub unsafe fn streamable_to_string<T: Copy>(ret: *mut basic_string<i8>, streamable: *const T)
where
    basic_ostream: ostream::Shl<T>,
{
    {
        rt::temp!(t, Message);
        Message::construct(t.p());
        Message::get_string(ret, Message::shl::<T>(t.live(), *streamable));
    }
}

pub unsafe fn streamable_to_string_i32(ret: *mut basic_string<i8>, streamable: *const *mut i32) {
    {
        rt::temp!(t, Message);
        Message::construct(t.p());
        Message::get_string(ret, Message::shl_i32_2(t.live(), *streamable));
    }
}

impl StreamableToString<i8, *mut i8> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn streamable_to_string(ret: Self, streamable: *const *mut i8) { streamable_to_string_i8(ret, streamable) }
}

impl StreamableToString<i32, *mut i32> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn streamable_to_string(ret: Self, streamable: *const *mut i32) { streamable_to_string_i32(ret, streamable) }
}
