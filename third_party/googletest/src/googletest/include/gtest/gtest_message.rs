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

use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::Shl;
use crate::src::base::string_format::OpShl;
use crate::src::compiler::operator;
use crate::third_party::googletest::src::googlemock::src::gmock::StreamableToString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ShlI8;
use rt::{Place as _, Ptr, Text as _};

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
    pub ss: unique_ptr<stringstream, default_delete<stringstream>>,
}

impl Message {
    #[inline]
    pub unsafe fn destroy(&self) { self.ss.destroy::<(), (), (), ()>(); }

    /// Copy constructor.
    #[inline]
    pub unsafe fn new_copy(msg: Ptr<Self>) -> Self {
        let p = rt::operator_new(size_of::<stringstream>()).cast::<stringstream>();
        p.construct();
        let this = Self { ss: unique_ptr::with_ptr(p) };
        // NOLINT
        {
            let a = this.ss.deref().cast::<u8>().add(16).cast::<ostream>();
            rt::object!(string, t = msg.get_string());
            print_string(a, t);
        }
        this
    }

    /// Streams a non-pointer value to this object. If building a version of
    /// GoogleTest with ABSL, this overload is only enabled if the value does not
    /// have an AbslStringify definition.
    #[inline]
    pub unsafe fn shl_3<T: Copy, U: Copy>(&self, val: T) -> Ptr<Self>
    where
        Ptr<ostream>: OpShl<T, U>,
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
        <Ptr<ostream> as OpShl<T, U>>::op_shl(self.ss.deref().cast::<u8>().add(16).cast(), val);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_i8_array<const N: usize>(&self, val: Ptr<[i8; N]>) -> Ptr<Self> {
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
        print_str(self.ss.deref().cast::<u8>().add(16).cast(), val.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(&self, val: T) -> Ptr<Self>
    where
        ostream: Shl<T>,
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
        <ostream as Shl<T>>::shl(&self.ss.deref().cast::<u8>().add(16).cast::<ostream>(), val);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(&self, val: T) -> Ptr<Self>
    where
        Ptr<ostream>: operator::OpShl<T>,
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
        <Ptr<ostream> as operator::OpShl<T>>::op_shl(self.ss.deref().cast::<u8>().add(16).cast(), val);
        self.p()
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
    pub unsafe fn shl_4(&self, pointer: Ptr<i8>) -> Ptr<Self> {
        // NOLINT
        if pointer.is_null() {
            print_str(self.ss.deref().cast::<u8>().add(16).cast(), c"(null)".p());
        } else {
            print_str(self.ss.deref().cast::<u8>().add(16).cast(), pointer);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_string(&self, val: Ptr<string>) -> Ptr<Self> {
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
        print_string(self.ss.deref().cast::<u8>().add(16).cast(), val);
        self.p()
    }

    /// Since the basic IO manipulators are overloaded for both narrow
    /// and wide streams, we have to provide this specialized definition
    /// of operator <<, even though its body is the same as the
    /// templatized version above.  Without this definition, streaming
    /// endl or other basic IO manipulators to Message will confuse the
    /// compiler.
    #[inline]
    pub unsafe fn shl_fn(&self, val: Option<unsafe fn(*mut ostream) -> *mut ostream>) -> Ptr<Self> {
        self.ss.deref().cast::<u8>().add(16).cast::<ostream>().shl(val);
        self.p()
    }

    /// Instead of 1/0, we want to see true/false for bool values.
    #[inline]
    pub unsafe fn shl_bool(&self, b: bool) -> Ptr<Self> { self.shl_4(if b { c"true".p() } else { c"false".p() }) }
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::destroy(&*this) }
}

impl<const N: usize> ShlI8<[i8; N]> for Message {
    #[inline(always)]
    unsafe fn shl(&self, val: Ptr<[i8; N]>) -> Ptr<Message> { Message::shl_i8_array::<N>(self, val) }
}

rt::forward!(Message as gtest_assertion_result::Shl<f64, f64>: shl(&self, val: f64) -> Ptr<Message> = Self::shl::<f64>);
rt::forward!(Message as gtest_assertion_result::Shl<f32, f32>: shl(&self, val: f32) -> Ptr<Message> = Self::shl::<f32>);
rt::forward!(Message as gtest_assertion_result::Shl<i32, i32>: shl(&self, val: i32) -> Ptr<Message> = Self::shl::<i32>);
rt::forward!(Message as gtest_assertion_result::Shl<i64, i64>: shl(&self, val: i64) -> Ptr<Message> = Self::shl::<i64>);
rt::forward!(Message as gtest_assertion_result::Shl<isize, isize>: shl(&self, val: isize) -> Ptr<Message> = Self::shl::<isize>);
rt::forward!(Message as gtest_assertion_result::Shl<i16, i16>: shl(&self, val: i16) -> Ptr<Message> = Self::shl::<i16>);
rt::forward!(Message as gtest_assertion_result::Shl<u32, u32>: shl(&self, val: u32) -> Ptr<Message> = Self::shl::<u32>);
rt::forward!(Message as gtest_assertion_result::Shl<u64, u64>: shl(&self, val: u64) -> Ptr<Message> = Self::shl::<u64>);
rt::forward!(Message as gtest_assertion_result::Shl<usize, usize>: shl(&self, val: usize) -> Ptr<Message> = Self::shl::<usize>);
rt::forward!(Message as gtest_assertion_result::Shl<u16, u16>: shl(&self, val: u16) -> Ptr<Message> = Self::shl::<u16>);
rt::forward!(Message as ShlI8<string>: shl(&self, val: Ptr<string>) -> Ptr<Message> = Self::shl_string);

impl gtest_assertion_result::Shl<Ptr<i8>, i8> for Message {
    #[inline(always)]
    unsafe fn shl(&self, pointer: Ptr<i8>) -> Ptr<Message> { Message::shl_4(self, pointer) }
}

/// Streams a Message to an ostream.
#[inline]
pub unsafe fn print_message(os: Ptr<ostream>, sb: Ptr<Message>) -> Ptr<ostream> {
    rt::object!(string, t = sb.get_string());
    print_string(os, t)
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<Message>>: op_shl(os: Self, sb: Ptr<Message>) -> Self = print_message);

/// Converts a streamable value to an std::string.  A NULL pointer is
/// converted to "(null)".  When the input value is a ::string,
/// ::std::string, ::wstring, or ::std::wstring object, each NUL
/// character in it is replaced with "\\0".
pub unsafe fn streamable_to_string<T: Copy, U: Copy>(ret: Ptr<string>, streamable: Ptr<T>)
where
    Message: gtest_assertion_result::Shl<T, U>,
{
    rt::object!(t = Message::construct());
    <Message as gtest_assertion_result::Shl<T, U>>::shl(&t, *streamable).get_string(ret);
}

pub unsafe fn streamable_to_string_i32(ret: Ptr<string>, streamable: Ptr<Ptr<i32>>) {
    rt::object!(t = Message::construct());
    t.shl_i32_mut(*streamable).get_string(ret);
}

rt::forward!(Ptr<string> as StreamableToString<Ptr<i8>>: streamable_to_string(ret: Self, streamable: Ptr<Ptr<i8>>) = streamable_to_string::<Ptr<i8>, i8>);
rt::forward!(Ptr<string> as StreamableToString<i32>: streamable_to_string(ret: Self, streamable: Ptr<i32>) = streamable_to_string::<i32, i32>);
rt::forward!(Ptr<string> as StreamableToString<isize>: streamable_to_string(ret: Self, streamable: Ptr<isize>) = streamable_to_string::<isize, isize>);
rt::forward!(Ptr<string> as StreamableToString<Ptr<i32>>: streamable_to_string(ret: Self, streamable: Ptr<Ptr<i32>>) = streamable_to_string_i32);
