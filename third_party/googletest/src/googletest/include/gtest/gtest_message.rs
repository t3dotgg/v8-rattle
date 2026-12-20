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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::unique_ptr::unique_ptr_stringstream;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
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
    pub ss_: unique_ptr_stringstream,
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::dtor(this) }
}

impl Message {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_stringstream::__Cr_dtor_67040(&raw mut (*this).ss_); }

    /// Copy constructor.
    #[inline]
    pub unsafe fn new(msg: *const Self) -> Self {
        let p_1 = rt::operator_new(size_of::<stringstream>()) as *mut stringstream;
        stringstream::ctor(p_1);
        let this = Self { ss_: unique_ptr_stringstream::new_165(p_1) };
        // NOLINT
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                (this.ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                {
                    Self::GetString(t_2.p(), msg);
                    t_2.live()
                },
            );
        }
        this
    }

    /// Streams a non-pointer value to this object. If building a version of
    /// GoogleTest with ABSL, this overload is only enabled if the value does not
    /// have an AbslStringify definition.
    #[inline]
    pub unsafe fn testing_op_shl_i8_i8_ref_132_fc2ee(this: *mut Self, val: i8) -> *mut Self {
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
        op_shl_char_traits_i8(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_i8_array_ref<const N: usize>(this: *mut Self, val: *const [i8; N]) -> *mut Self {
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
        op_shl_char_traits_i8_i8_ptr(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_f64(this: *mut Self, val: f64) -> *mut Self {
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
        ostream::op_shl_f64(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_i32(this: *mut Self, val: i32) -> *mut Self {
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
        ostream::op_shl_i32(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_isize(this: *mut Self, val: isize) -> *mut Self {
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
        ostream::op_shl_isize(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, val: *const basic_string<i8>) -> *mut Self {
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
        op_shl_i8_char_traits_i8_allocator_i8(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_Message(this: *mut Self, val: *const Self) -> *mut Self {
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
        op_shl(((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_TestPartResult(this: *mut Self, val: *const TestPartResult) -> *mut Self {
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
        crate::third_party::googletest::src::googletest::src::gtest_test_part::op_shl(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_usize(this: *mut Self, val: usize) -> *mut Self {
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
        ostream::op_shl_usize(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
    pub unsafe fn op_shl_i8_i8_ptr_ref(this: *mut Self, pointer: *mut i8) -> *mut Self {
        // NOLINT
        if pointer.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"(null)".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                pointer,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8(this: *mut Self, pointer: *const i8) -> *mut Self {
        // NOLINT
        if pointer.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"(null)".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
    pub unsafe fn op_shl(this: *mut Self, val: Option<unsafe fn(*mut ostream) -> *mut ostream>) -> *mut Self {
        ostream::__Cr_op_shl_fn_54236(
            ((*this).ss_.op_deref() as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            val,
        );
        this
    }

    /// Instead of 1/0, we want to see true/false for bool values.
    #[inline]
    pub unsafe fn op_shl_bool(this: *mut Self, b: bool) -> *mut Self {
        Self::op_shl_const_i8(this, if b { c"true".as_ptr() } else { c"false".as_ptr() })
    }
}

/// Streams a Message to an ostream.
#[inline]
pub unsafe fn op_shl(os: *mut ostream, sb: *const Message) -> *mut ostream {
    rt::temp!(t_1, basic_string<i8>);
    Message::GetString(t_1.p(), sb);
    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
}

/// Converts a streamable value to an std::string.  A NULL pointer is
/// converted to "(null)".  When the input value is a ::string,
/// ::std::string, ::wstring, or ::std::wstring object, each NUL
/// character in it is replaced with "\\0".
pub unsafe fn StreamableToString_i8_ptr(ret: *mut basic_string<i8>, streamable: *const *mut i8) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::op_shl_i8_i8_ptr_ref(t_1.live(), *streamable));
    }
}

pub unsafe fn StreamableToString_i32(ret: *mut basic_string<i8>, streamable: *const i32) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::op_shl_i32(t_1.live(), *streamable));
    }
}

pub unsafe fn StreamableToString_isize(ret: *mut basic_string<i8>, streamable: *const isize) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::op_shl_isize(t_1.live(), *streamable));
    }
}

pub unsafe fn StreamableToString_i32_ptr(ret: *mut basic_string<i8>, streamable: *const *mut i32) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::testing_op_shl_i32_ptr_9818e(t_1.live(), *streamable));
    }
}
