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

use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_stringstream;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;

// The Message class works like an ostream repeater.
//
// Typical usage:
//
//   1. You stream a bunch of values to a Message object.
//      It will remember the text in a stringstream.
//   2. Then you stream the Message object to an ostream.
//      This causes the text in the Message to be streamed
//      to the ostream.
//
// For example;
//
//   testing::Message foo;
//   foo << 1 << " != " << 2;
//   std::cout << foo;
//
// will print "1 != 2".
//
// Message is not intended to be inherited from.  In particular, its
// destructor is not virtual.
//
// Note that stringstream behaves differently in gcc and in MSVC.  You
// can stream a NULL char pointer to it in the former, but not in the
// latter (it causes an access violation if you do).  The Message
// class hides this difference by treating a NULL char pointer as
// "(null)".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    // We'll hold the text streamed to this object here.
    pub ss_: unique_ptr_stringstream,
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::dtor(this) }
}

impl Message {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_stringstream::dtor(&raw mut (*this).ss_); }

    // Copy constructor.
    #[inline]
    pub unsafe fn new(msg: *const Self) -> Self {
        let p_1 = rt::operator_new(size_of::<stringstream>()) as *mut stringstream;
        stringstream::ctor(p_1);
        let this = Self { ss_: unique_ptr_stringstream::new_default_delete_stringstream_0(p_1) };
        {
            rt::temp!(t_2, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                (this.ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                {
                    Self::GetString(t_2.p(), msg);
                    t_2.live()
                },
            );
        }
        this
    }

    // Streams a non-pointer value to this object. If building a version of
    // GoogleTest with ABSL, this overload is only enabled if the value does not
    // have an AbslStringify definition.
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
        op_shl_char_traits_i8(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_f0531(this: *mut Self, val: *const [i8; 100]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_78583(this: *mut Self, val: *const [i8; 106]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_bb78a(this: *mut Self, val: *const [i8; 10]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_a9bf2(this: *mut Self, val: *const [i8; 11]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_cf70c(this: *mut Self, val: *const [i8; 12]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_84aa3(this: *mut Self, val: *const [i8; 13]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_2df3b(this: *mut Self, val: *const [i8; 14]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_0e737(this: *mut Self, val: *const [i8; 15]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_a49dc(this: *mut Self, val: *const [i8; 16]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_7b53c(this: *mut Self, val: *const [i8; 17]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_6f425(this: *mut Self, val: *const [i8; 18]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_690e6(this: *mut Self, val: *const [i8; 19]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_9699c(this: *mut Self, val: *const [i8; 20]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_e1e74(this: *mut Self, val: *const [i8; 21]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_379a6(this: *mut Self, val: *const [i8; 22]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_2a6c2(this: *mut Self, val: *const [i8; 24]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_8e711(this: *mut Self, val: *const [i8; 256]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_a3283(this: *mut Self, val: *const [i8; 25]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_ac3b6(this: *mut Self, val: *const [i8; 27]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_a256a(this: *mut Self, val: *const [i8; 28]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_ecfaa(this: *mut Self, val: *const [i8; 29]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_e880c(this: *mut Self, val: *const [i8; 2]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_103b2(this: *mut Self, val: *const [i8; 30]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_57512(this: *mut Self, val: *const [i8; 32]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_3f588(this: *mut Self, val: *const [i8; 33]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_774c9(this: *mut Self, val: *const [i8; 35]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_b55bc(this: *mut Self, val: *const [i8; 38]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_0c75e(this: *mut Self, val: *const [i8; 39]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_a3dc7(this: *mut Self, val: *const [i8; 3]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_8e573(this: *mut Self, val: *const [i8; 40]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_7f9db(this: *mut Self, val: *const [i8; 47]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_9ba5f(this: *mut Self, val: *const [i8; 4]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_79478(this: *mut Self, val: *const [i8; 50]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_66f00(this: *mut Self, val: *const [i8; 51]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_07e22(this: *mut Self, val: *const [i8; 53]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_9f15e(this: *mut Self, val: *const [i8; 5]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_d40d1(this: *mut Self, val: *const [i8; 60]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_049fe(this: *mut Self, val: *const [i8; 61]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_40c1c(this: *mut Self, val: *const [i8; 62]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_51060(this: *mut Self, val: *const [i8; 63]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_4fb5a(this: *mut Self, val: *const [i8; 65]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_11a16(this: *mut Self, val: *const [i8; 68]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_75f1a(this: *mut Self, val: *const [i8; 6]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_e2c17(this: *mut Self, val: *const [i8; 7]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_18d93(this: *mut Self, val: *const [i8; 8]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_772c7(this: *mut Self, val: *const [i8; 93]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val as *const i8,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_5c52a(this: *mut Self, val: *const [i8; 9]) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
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
        ostream::op_shl_f64(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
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
        ostream::op_shl_i32(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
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
        ostream::op_shl_isize(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, val: *const string) -> *mut Self {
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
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
        op_shl(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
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
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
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
        ostream::op_shl_usize(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    // Streams a pointer value to this object.
    //
    // This function is an overload of the previous one.  When you
    // stream a pointer to a Message, this definition will be used as it
    // is more specialized.  (The C++ Standard, section
    // [temp.func.order].)  If you stream a non-pointer, then the
    // previous definition will be used.
    //
    // The reason for this overload is that streaming a NULL pointer to
    // ostream is undefined behavior.  Depending on the compiler, you
    // may get "0", "(nil)", "(null)", or an access violation.  To
    // ensure consistent result across compilers, we always treat NULL
    // as "(null)".
    #[inline]
    pub unsafe fn op_shl_i8_i8_ptr_ref(this: *mut Self, pointer: *mut i8) -> *mut Self {
        if pointer.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                c"(null)".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                pointer,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8(this: *mut Self, pointer: *const i8) -> *mut Self {
        if pointer.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                c"(null)".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                pointer,
            );
        }
        this
    }

    // Since the basic IO manipulators are overloaded for both narrow
    // and wide streams, we have to provide this specialized definition
    // of operator <<, even though its body is the same as the
    // templatized version above.  Without this definition, streaming
    // endl or other basic IO manipulators to Message will confuse the
    // compiler.
    #[inline]
    pub unsafe fn op_shl(this: *mut Self, val: Option<unsafe fn(*mut ostream) -> *mut ostream>) -> *mut Self {
        ostream::__Cr_op_shl_fn_54236(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    // Instead of 1/0, we want to see true/false for bool values.
    #[inline]
    pub unsafe fn op_shl_bool(this: *mut Self, b: bool) -> *mut Self {
        Self::op_shl_const_i8(this, if b { c"true".as_ptr() } else { c"false".as_ptr() })
    }
}

// Streams a Message to an ostream.
#[inline]
pub unsafe fn op_shl(os: *mut ostream, sb: *const Message) -> *mut ostream {
    rt::temp!(t_1, string);
    Message::GetString(t_1.p(), sb);
    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
}

// Converts a streamable value to an std::string.  A NULL pointer is
// converted to "(null)".  When the input value is a ::string,
// ::std::string, ::wstring, or ::std::wstring object, each NUL
// character in it is replaced with "\\0".
pub unsafe fn StreamableToString_i8_ptr(ret: *mut string, streamable: *const *mut i8) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::op_shl_i8_i8_ptr_ref(t_1.live(), *streamable));
    }
}

pub unsafe fn StreamableToString_i32(ret: *mut string, streamable: *const i32) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::op_shl_i32(t_1.live(), *streamable));
    }
}

pub unsafe fn StreamableToString_isize(ret: *mut string, streamable: *const isize) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::op_shl_isize(t_1.live(), *streamable));
    }
}

pub unsafe fn StreamableToString_i32_ptr(ret: *mut string, streamable: *const *mut i32) {
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(ret, Message::testing_op_shl_i32_ptr_9818e(t_1.live(), *streamable));
    }
}
