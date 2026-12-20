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

use crate::lib::filesystem::{path, print_path};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::src::compiler::operator::Operator;
use crate::src::wasm::value_type::{CanonicalTypeIndex, print_type_index};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::ostream::print_i8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use rt::offset_of;

impl Message {
    /// Streams a non-pointer value to this object. If building a version of
    /// GoogleTest with ABSL, this overload is only enabled if the value does not
    /// have an AbslStringify definition.
    #[inline]
    pub unsafe fn shl_i8(this: *mut Self, val: i8) -> *mut Self {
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
        print_i8(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_path(this: *mut Self, val: *const path) -> *mut Self {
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
        print_path(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_canonical_type_index(this: *mut Self, val: CanonicalTypeIndex) -> *mut Self {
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
        print_type_index(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val.base,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_wasm_opcode(this: *mut Self, val: WasmOpcode) -> *mut Self {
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
        basic_ostream::shl_i32(
            ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            val as i32,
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
    pub unsafe fn shl_operator(this: *mut Self, pointer: *const Operator) -> *mut Self {
        // NOLINT
        if pointer.is_null() {
            print_str(
                ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"(null)".as_ptr(),
            );
        } else {
            basic_ostream::shl_void(
                ((*this).ss.deref() as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                pointer as *const rt::c_void,
            );
        }
        this
    }
}
