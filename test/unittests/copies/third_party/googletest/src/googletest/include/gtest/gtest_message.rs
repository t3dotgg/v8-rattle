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

use crate::lib::__filesystem::path::{op_shl_i8_char_traits_i8, path};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8, ostream};
use crate::src::codegen::machine_type::{MachineRepresentation, op_shl_MachineRepresentation};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::op_shl_BranchHint;
use crate::src::compiler::feedback_source::{FeedbackSource, op_shl};
use crate::src::compiler::globals::{CheckForMinusZeroMode, op_shl_CheckForMinusZeroMode};
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckTaggedInputMode, NumberOperationHint, op_shl_CheckTaggedInputMode, op_shl_NumberOperationHint,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::handles::handles::{Handle_HeapObject, op_shl_HeapObject};
use crate::src::interpreter::bytecode_operands::{OperandScale, op_shl_OperandScale_ref};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::op_shl_InstanceType;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::compiler::machine_operator_reducer_unittest::ComparisonBinaryOperator;
use crate::test_::unittests::compiler::machine_operator_unittest::{
    OptionalOperatorEntry, PureOperator, op_shl_OptionalOperatorEntry_ref,
};
use crate::test_::unittests::copies::lib::__ostream::basic_ostream::op_shl_char_traits_i8;
use crate::test_::unittests::copies::src::utils::ostreams::{
    PrintIteratorRange_Float32_ptr, PrintIteratorRange_Simd128_ptr, PrintIteratorRange_i32_ptr, op_shl_Float32_ptr,
    op_shl_Simd128_ptr, op_shl_i32_ptr,
};
use crate::test_::unittests::wasm::function_body_decoder_unittest::PrintOpcodes;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::PrintRecgroupsWithSameId;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;

impl Message {
    // Streams a non-pointer value to this object. If building a version of
    // GoogleTest with ABSL, this overload is only enabled if the value does not
    // have an AbslStringify definition.
    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_74429(this: *mut Self, val: *const [i8; 26]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_84e4d(this: *mut Self, val: *const [i8; 34]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_0febe(this: *mut Self, val: *const [i8; 36]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_ce83b(this: *mut Self, val: *const [i8; 37]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_51bd7(this: *mut Self, val: *const [i8; 42]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_642cf(this: *mut Self, val: *const [i8; 48]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_72168(this: *mut Self, val: *const [i8; 49]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_32606(this: *mut Self, val: *const [i8; 52]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_b5b70(this: *mut Self, val: *const [i8; 55]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_c1885(this: *mut Self, val: *const [i8; 79]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_7f3f0(this: *mut Self, val: *const [i8; 81]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_6053c(this: *mut Self, val: *const [i8; 83]) -> *mut Self {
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
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_132_4d61d(this: *mut Self, val: *const [i8; 98]) -> *mut Self {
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
    pub unsafe fn op_shl_f32(this: *mut Self, val: f32) -> *mut Self {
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
        ostream::op_shl_f32(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_i64(this: *mut Self, val: i64) -> *mut Self {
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
        ostream::op_shl_i64(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_i16(this: *mut Self, val: i16) -> *mut Self {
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
        ostream::op_shl_i16(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn testing_op_shl_i8_i8_ref_132_79f97(this: *mut Self, val: i8) -> *mut Self {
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
    pub unsafe fn op_shl_path(this: *mut Self, val: *const path) -> *mut Self {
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
        op_shl_i8_char_traits_i8(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_u8(this: *mut Self, val: u8) -> *mut Self {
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
        op_shl_char_traits_i8_u8(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_u32(this: *mut Self, val: u32) -> *mut Self {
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
        ostream::op_shl_u32(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_u64(this: *mut Self, val: u64) -> *mut Self {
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
        ostream::op_shl_u64(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_u16(this: *mut Self, val: u16) -> *mut Self {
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
        ostream::op_shl_u16(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_BranchHint(this: *mut Self, val: BranchHint) -> *mut Self {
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
        op_shl_BranchHint(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Handle_HeapObject(this: *mut Self, val: Handle_HeapObject) -> *mut Self {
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
        op_shl_HeapObject(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_InstanceType(this: *mut Self, val: InstanceType) -> *mut Self {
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
        op_shl_InstanceType(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_MachineRepresentation(this: *mut Self, val: MachineRepresentation) -> *mut Self {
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
        op_shl_MachineRepresentation(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintIteratorRange_i32_ptr(
        this: *mut Self,
        val: *const PrintIteratorRange_i32_ptr,
    ) -> *mut Self {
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
        op_shl_i32_ptr(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintIteratorRange_Float32_ptr(
        this: *mut Self,
        val: *const PrintIteratorRange_Float32_ptr,
    ) -> *mut Self {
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
        op_shl_Float32_ptr(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintIteratorRange_Simd128_ptr(
        this: *mut Self,
        val: *const PrintIteratorRange_Simd128_ptr,
    ) -> *mut Self {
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
        op_shl_Simd128_ptr(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_CheckForMinusZeroMode(this: *mut Self, val: CheckForMinusZeroMode) -> *mut Self {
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
        op_shl_CheckForMinusZeroMode(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_CheckTaggedInputMode(this: *mut Self, val: CheckTaggedInputMode) -> *mut Self {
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
        op_shl_CheckTaggedInputMode(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_FeedbackSource(this: *mut Self, val: *const FeedbackSource) -> *mut Self {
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
    pub unsafe fn op_shl_Value(this: *mut Self, val: IrOpcode_Value) -> *mut Self {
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
        crate::src::compiler::opcodes::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_NumberOperationHint(this: *mut Self, val: NumberOperationHint) -> *mut Self {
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
        op_shl_NumberOperationHint(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Type(this: *mut Self, val: Type) -> *mut Self {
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
        crate::src::compiler::turbofan_types::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_ComparisonBinaryOperator(this: *mut Self, val: *const ComparisonBinaryOperator) -> *mut Self {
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
        crate::test_::unittests::compiler::machine_operator_reducer_unittest::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_OptionalOperatorEntry(this: *mut Self, val: *const OptionalOperatorEntry) -> *mut Self {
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
        op_shl_OptionalOperatorEntry_ref(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_PureOperator(this: *mut Self, val: *const PureOperator) -> *mut Self {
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
        crate::test_::unittests::compiler::machine_operator_unittest::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_Bytecode(this: *mut Self, val: *const Bytecode) -> *mut Self {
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
        crate::src::interpreter::bytecodes::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_OperandScale(this: *mut Self, val: *const OperandScale) -> *mut Self {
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
        op_shl_OperandScale_ref(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val);
        this
    }

    #[inline]
    pub unsafe fn op_shl_CanonicalTypeIndex(this: *mut Self, val: CanonicalTypeIndex) -> *mut Self {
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
        crate::src::wasm::value_type::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val.base,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintOpcodes(this: *mut Self, val: *const PrintOpcodes) -> *mut Self {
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
        crate::test_::unittests::wasm::function_body_decoder_unittest::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_WasmOpcode(this: *mut Self, val: WasmOpcode) -> *mut Self {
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
        ostream::op_shl_i32(((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream, val as i32);
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintRecgroupsWithSameId(this: *mut Self, val: *const PrintRecgroupsWithSameId) -> *mut Self {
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
        crate::test_::unittests::wasm::type_canonicalization_fuzztest::op_shl(
            ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
            val,
        );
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
    pub unsafe fn op_shl_const_Operator(this: *mut Self, pointer: *const Operator) -> *mut Self {
        if pointer.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                c"(null)".as_ptr(),
            );
        } else {
            ostream::op_shl_void_ptr(
                ((*this).ss_.op_deref_stringstream_ptr_0() as *mut u8).add(16) as *mut ostream,
                pointer as *const rt::c_void,
            );
        }
        this
    }
}
