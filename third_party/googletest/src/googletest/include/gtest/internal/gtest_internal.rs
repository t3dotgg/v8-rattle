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
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8, strchr_i8_ptr_i32_83a14};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::swiss_hash_table_helpers::{GroupPortableImpl, GroupSse2Polyfill};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType};
use crate::src::wasm::wasm_module::AddressType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::StreamableToString_i32;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTEST_FATAL, GTestLog, IsSpace,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, IsTrue};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{
    FloatTyperTest_Divide_Test, FloatTyperTest_SetWithSpecialsAndOverflow_Test, WordTyperTest_Add_Test,
    WordTyperTest_WidenExponential_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_0f0a, FlatTupleBase_15f7, FlatTupleBase_395a, FlatTupleBase_563e, FlatTupleBase_64b5,
    FlatTupleBase_7021, FlatTupleBase_888a, FlatTupleBase_a171, FlatTupleBase_a441, FlatTupleBase_a9f8,
    FlatTupleBase_ac4b, FlatTupleBase_cb6c, FlatTupleBase_f06c, FlatTupleBase_f6db, FlatTuple_2b9d,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    MinorGCTestForType_GenerationalBarrierDeferredTracing_Test,
    MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test,
    MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test, MinorGCTestForType_MinorCollection_Test,
    MinorGCTestForType_OldObjectIsNotVisited_Test, MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test,
    MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test,
    MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test, MinorGCTestForType_StickyBits_Test, SimpleGCed,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::WithUnifiedHeap;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithHeapInternals};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::WithInnerPointerResolutionMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::memory_measurement_unittest::WithMockPlatformMixin_TestWithPlatform;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{SharedHeapTestBase, StateWithHandle, StateWithRawPointer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin,
    WithIsolateScopeMixin, WithIsolateScopeMixin_d3d0, WithZoneMixin,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::FunctionBodyDecoderTestBase;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    internal_Types_012b3, internal_Types_02d3f, internal_Types_042e3, internal_Types_07ba7, internal_Types_18225,
    internal_Types_33b83, internal_Types_34443, internal_Types_40e03, internal_Types_4b3c1, internal_Types_587f9,
    internal_Types_7fff3, internal_Types_92f3f, internal_Types_c4e85, internal_Types_d6cc7, internal_Types_d7d49,
    internal_Types_e7ad7, internal_Types_eb993, internal_Types_fc36b,
};
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::cbor_test::AppendString8EntryToMapTest_AppendThreeEntries_Test;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::json_test::{
    ConvertJSONToCBORTest_RoundTripValidJson16_Test, ConvertJSONToCBORTest_RoundTripValidJson_Test,
};

/// Returns the optimal edits to go from 'left' to 'right'.
/// All edits cost the same, with replace having lower priority than
/// add/remove.
/// Simple implementation of the Wagner-Fischer algorithm.
/// See https://en.wikipedia.org/wiki/Wagner-Fischer_algorithm
pub type EditType = u32;
pub const kMatch: EditType = 0;
pub const kAdd: EditType = 1;
pub const kRemove: EditType = 2;
pub const kReplace: EditType = 3;

/// This template class represents an IEEE floating-point number
/// (either single-precision or double-precision, depending on the
/// template parameters).
///
/// The purpose of this class is to do more sophisticated number
/// comparison.  (Due to round-off error, etc, it's very unlikely that
/// two floating-points will be equal exactly.  Hence a naive
/// comparison by the == operation often doesn't work.)
///
/// Format of IEEE floating-point:
///
///   The most-significant bit being the leftmost, an IEEE
///   floating-point looks like
///
///     sign_bit exponent_bits fraction_bits
///
///   Here, sign_bit is a single bit that designates the sign of the
///   number.
///
///   For float, there are 8 exponent bits and 23 fraction bits.
///
///   For double, there are 11 exponent bits and 52 fraction bits.
///
///   More details can be found at
///   https://en.wikipedia.org/wiki/IEEE_floating-point_standard.
///
/// Template parameter:
///
///   RawType: the raw floating-point type (either float or double)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPoint<RawType, T = u32> {
    /// The bits that represent the number.
    pub bits_: T,
    pub _of: std::marker::PhantomData<RawType>,
}

impl<RawType: Copy, T: Copy> FloatingPoint<RawType, T> {
    /// Constructs a FloatingPoint from a raw floating-point number.
    ///
    /// On an Intel CPU, passing a non-normalized NAN (Not a Number)
    /// around may change its bits, although the new value is guaranteed
    /// to be also a NAN.  Therefore, don't expect this constructor to
    /// preserve the bits in x when x is a NAN.
    #[inline]
    pub unsafe fn new(x: RawType) -> Self { Self { bits_: rt::bit_cast(x), _of: std::marker::PhantomData } }
}

/// Defines the abstract factory interface that creates instances
/// of a Test object.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryBase_vtable {
    pub destroy: unsafe fn(*mut TestFactoryBase),
    pub delete: unsafe fn(*mut TestFactoryBase),
    pub CreateTest: unsafe fn(*mut TestFactoryBase) -> *mut Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryBase {
    pub vptr: *const rt::Table,
}

#[cfg(feature = "testing")]
pub static TestFactoryBase_VTABLE: rt::Const<(rt::VTable<TestFactoryBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryBase_vtable {
        destroy: TestFactoryBase::dtor,
        delete: |p0| unsafe {
            TestFactoryBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: |p0| rt::pure_virtual(),
    },
},));

impl TestFactoryBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[cfg(feature = "testing")]
    pub unsafe fn CreateTest_by_pointer(p0: *mut Self) -> *mut Test {
        ((**(p0 as *const *const TestFactoryBase_vtable)).CreateTest)(p0)
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TestFactoryBase_VTABLE.0.0.slots as *const rt::Table } }
}

/// This class provides implementation of TestFactoryBase interface.
/// It is used in TEST and TEST_F macros.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl<TestClass> {
    pub base: TestFactoryBase,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_vtable<TestClass> {
    pub destroy: unsafe fn(*mut TestFactoryImpl<TestClass>),
    pub delete: unsafe fn(*mut TestFactoryImpl<TestClass>),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl<TestClass>) -> *mut Test,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_a0af =
    TestFactoryImpl<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_a0af_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_d2e6 =
    TestFactoryImpl<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_d2e6_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_ecf9 =
    TestFactoryImpl<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_ecf9_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_8d26 =
    TestFactoryImpl<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_8d26_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_29dc =
    TestFactoryImpl<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_29dc_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_6cf5 =
    TestFactoryImpl<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_6cf5_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1935 = TestFactoryImpl<MinorGCTestForType_MinorCollection_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1935_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_MinorCollection_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_e01a = TestFactoryImpl<MinorGCTestForType_MinorCollection_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_e01a_vtable = TestFactoryImpl_vtable<MinorGCTestForType_MinorCollection_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1fe3 = TestFactoryImpl<MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1fe3_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_e0cf = TestFactoryImpl<MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_e0cf_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1de6 =
    TestFactoryImpl<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1de6_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_d917 =
    TestFactoryImpl<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_d917_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_c16b =
    TestFactoryImpl<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_c16b_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_2894 =
    TestFactoryImpl<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_2894_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_01d7 =
    TestFactoryImpl<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_01d7_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_5666 =
    TestFactoryImpl<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_5666_vtable =
    TestFactoryImpl_vtable<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_211f = TestFactoryImpl<MinorGCTestForType_StickyBits_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_211f_vtable = TestFactoryImpl_vtable<MinorGCTestForType_StickyBits_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_781a = TestFactoryImpl<MinorGCTestForType_StickyBits_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_781a_vtable = TestFactoryImpl_vtable<MinorGCTestForType_StickyBits_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_adab = TestFactoryImpl<FloatTyperTest_Divide_Test<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_adab_vtable = TestFactoryImpl_vtable<FloatTyperTest_Divide_Test<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1a2e = TestFactoryImpl<FloatTyperTest_Divide_Test<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1a2e_vtable = TestFactoryImpl_vtable<FloatTyperTest_Divide_Test<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_fe92 = TestFactoryImpl<FloatTyperTest_SetWithSpecialsAndOverflow_Test<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_fe92_vtable =
    TestFactoryImpl_vtable<FloatTyperTest_SetWithSpecialsAndOverflow_Test<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_e093 = TestFactoryImpl<FloatTyperTest_SetWithSpecialsAndOverflow_Test<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_e093_vtable =
    TestFactoryImpl_vtable<FloatTyperTest_SetWithSpecialsAndOverflow_Test<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_6480 = TestFactoryImpl<WordTyperTest_Add_Test<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_6480_vtable = TestFactoryImpl_vtable<WordTyperTest_Add_Test<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_3adb = TestFactoryImpl<WordTyperTest_Add_Test<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_3adb_vtable = TestFactoryImpl_vtable<WordTyperTest_Add_Test<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_0265 = TestFactoryImpl<WordTyperTest_WidenExponential_Test<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_0265_vtable = TestFactoryImpl_vtable<WordTyperTest_WidenExponential_Test<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_460d = TestFactoryImpl<WordTyperTest_WidenExponential_Test<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_460d_vtable = TestFactoryImpl_vtable<WordTyperTest_WidenExponential_Test<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_f04e = TestFactoryImpl<AppendString8EntryToMapTest_AppendThreeEntries_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_f04e_vtable =
    TestFactoryImpl_vtable<AppendString8EntryToMapTest_AppendThreeEntries_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1c12 = TestFactoryImpl<ConvertJSONToCBORTest_RoundTripValidJson16_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_1c12_vtable =
    TestFactoryImpl_vtable<ConvertJSONToCBORTest_RoundTripValidJson16_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_64ec = TestFactoryImpl<ConvertJSONToCBORTest_RoundTripValidJson_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImpl_64ec_vtable =
    TestFactoryImpl_vtable<ConvertJSONToCBORTest_RoundTripValidJson_Test<basic_string<i8>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLocation {
    pub file: basic_string<i8>,
    pub line: i32,
}

impl rt::Destroy for CodeLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeLocation) { CodeLocation::dtor(this) }
}

impl CodeLocation {
    #[inline]
    pub unsafe fn internal_ctor_CodeLocation_ref_6ea72(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).file, &raw const (*p1).file);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn internal_ctor_CodeLocation_ref_1344c(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).file, &raw mut (*p1).file);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).file); }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, a_file: *mut basic_string<i8>, a_line: i32) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).file, a_file);
        (*this).line = a_line;
    }
}

#[inline]
pub unsafe fn GetNotDefaultOrNull(a: Option<unsafe fn()>, def: Option<unsafe fn()>) -> Option<unsafe fn()> {
    if rt::fn_address(a) == rt::fn_address(def) { None } else { a }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver<T> {
    pub base: T,
}

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_895c =
    SuiteApiResolver<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_df7f =
    SuiteApiResolver<MinorGCTestForType_GenerationalBarrierDeferredTracing_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_527b =
    SuiteApiResolver<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_2bac =
    SuiteApiResolver<MinorGCTestForType_InterGenerationalPointerForDifferentPageTypes_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_766e =
    SuiteApiResolver<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_1e32 =
    SuiteApiResolver<MinorGCTestForType_InterGenerationalPointerForSamePageTypes_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_98a3 = SuiteApiResolver<MinorGCTestForType_MinorCollection_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_95b2 = SuiteApiResolver<MinorGCTestForType_MinorCollection_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_74bc = SuiteApiResolver<MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_ca29 = SuiteApiResolver<MinorGCTestForType_OldObjectIsNotVisited_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_7bd1 =
    SuiteApiResolver<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_a768 =
    SuiteApiResolver<MinorGCTestForType_OmitGenerationalBarrierForOnStackObject_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_1ba8 =
    SuiteApiResolver<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_717c =
    SuiteApiResolver<MinorGCTestForType_OmitGenerationalBarrierForSentinels_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_7ee9 =
    SuiteApiResolver<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_5bc9 =
    SuiteApiResolver<MinorGCTestForType_RememberedSetInvalidationOnPromptlyFree_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_a141 = SuiteApiResolver<MinorGCTestForType_StickyBits_Test<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_983d = SuiteApiResolver<MinorGCTestForType_StickyBits_Test<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_2e3c =
    SuiteApiResolver<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_79f0 =
    SuiteApiResolver<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_8af0 = SuiteApiResolver<
    WithIsolateScopeMixin<
        WithIsolateMixin<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_6d26 = SuiteApiResolver<SharedHeapTestBase<StateWithHandle, false>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_280e = SuiteApiResolver<SharedHeapTestBase<StateWithHandle, true>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_e031 = SuiteApiResolver<SharedHeapTestBase<StateWithRawPointer, false>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_49f8 = SuiteApiResolver<SharedHeapTestBase<StateWithRawPointer, true>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_InnerPointerResolutionHeapTest =
    SuiteApiResolver<WithInnerPointerResolutionMixin<WithContextMixin<TestWithHeapInternals>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_f313 =
    SuiteApiResolver<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_d3d0>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_TestWithNativeContext =
    SuiteApiResolver<WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_0b05 =
    SuiteApiResolver<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin_d3d0>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_UnifiedHeapTest = SuiteApiResolver<WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_TestWithContextAndZone = SuiteApiResolver<WithZoneMixin<WithContextMixin<TestWithIsolate>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_TestWithZone = SuiteApiResolver<WithZoneMixin<WithDefaultPlatformMixin<Test>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_TestWithIsolateAndZone =
    SuiteApiResolver<WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_aacc = SuiteApiResolver<FloatTyperTest_Divide_Test<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_a13c = SuiteApiResolver<FloatTyperTest_Divide_Test<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_96fc = SuiteApiResolver<FloatTyperTest_SetWithSpecialsAndOverflow_Test<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_b410 = SuiteApiResolver<FloatTyperTest_SetWithSpecialsAndOverflow_Test<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_7968 = SuiteApiResolver<WordTyperTest_Add_Test<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_a8c4 = SuiteApiResolver<WordTyperTest_Add_Test<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_fa1e = SuiteApiResolver<WordTyperTest_WidenExponential_Test<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_d276 = SuiteApiResolver<WordTyperTest_WidenExponential_Test<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_FunctionBodyDecoderTest =
    SuiteApiResolver<FunctionBodyDecoderTestBase<WithDefaultPlatformMixin<Test>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_WasmUninitializedTestBase =
    SuiteApiResolver<WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_5e54 = SuiteApiResolver<WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_9743 =
    SuiteApiResolver<AppendString8EntryToMapTest_AppendThreeEntries_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_e2b0 = SuiteApiResolver<ConvertJSONToCBORTest_RoundTripValidJson16_Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolver_009d = SuiteApiResolver<ConvertJSONToCBORTest_RoundTripValidJson_Test<basic_string<i8>>>;

impl<T: Copy> SuiteApiResolver<T> {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
        filename: *const i8,
        line_num: i32,
    ) -> Option<unsafe fn()> {
        let test_case_fp = GetNotDefaultOrNull(Some(Test::SetUpTestCase), Some(Test::SetUpTestCase));
        let test_suite_fp = GetNotDefaultOrNull(Some(Test::SetUpTestSuite), Some(Test::SetUpTestSuite));
        if !IsTrue(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    512,
                );
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both SetUpTestSuite and SetUpTestCase, please make sure there is only one present at ".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
        filename: *const i8,
        line_num: i32,
    ) -> Option<unsafe fn()> {
        let test_case_fp = GetNotDefaultOrNull(Some(Test::SetUpTestCase), Some(Test::SetUpTestCase));
        let test_suite_fp = GetNotDefaultOrNull(Some(TestWithPlatform::SetUpTestSuite), Some(Test::SetUpTestSuite));
        if !IsTrue(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    512,
                );
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both SetUpTestSuite and SetUpTestCase, please make sure there is only one present at ".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
        filename: *const i8,
        line_num: i32,
    ) -> Option<unsafe fn()> {
        let test_case_fp = GetNotDefaultOrNull(Some(Test::TearDownTestCase), Some(Test::TearDownTestCase));
        let test_suite_fp = GetNotDefaultOrNull(Some(Test::TearDownTestSuite), Some(Test::TearDownTestSuite));
        if !IsTrue(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    533,
                );
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both TearDownTestSuite and TearDownTestCase, please make sure there is only one present at".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
        filename: *const i8,
        line_num: i32,
    ) -> Option<unsafe fn()> {
        let test_case_fp = GetNotDefaultOrNull(Some(Test::TearDownTestCase), Some(Test::TearDownTestCase));
        let test_suite_fp =
            GetNotDefaultOrNull(Some(TestWithPlatform::TearDownTestSuite), Some(Test::TearDownTestSuite));
        if !IsTrue(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    533,
                );
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both TearDownTestSuite and TearDownTestCase, please make sure there is only one present at".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }
}

/// State of the definition of a type-parameterized test suite.
/// Uses an intrusive linked list of caller-allocated POD RegisteredTest nodes
/// rather than an STL container.
/// REQUIRES: TypedTestSuitePState must be constexpr-constructible and trivially
/// destructible so that namespace-scope static instances defined by
/// TYPED_TEST_SUITE_P avoid -Wglobal-constructors and -Wexit-time-destructors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedTestSuitePState {
    pub registered_: bool,
    pub registered_tests_: *mut TypedTestSuitePState_RegisteredTest,
}

/// Caller-owned POD node linked into registered_tests_; must outlive this
/// TypedTestSuitePState instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedTestSuitePState_RegisteredTest {
    pub name: *const i8,
    pub file: *const i8,
    pub line: i32,
    pub next: *mut TypedTestSuitePState_RegisteredTest,
}

impl TypedTestSuitePState {
    #[inline]
    pub unsafe fn TestExists(self, test_name: *const basic_string<i8>) -> bool { !self.FindTest(test_name).is_null() }

    #[inline]
    pub unsafe fn FindTest(self, test_name: *const basic_string<i8>) -> *const TypedTestSuitePState_RegisteredTest {
        let mut it = self.registered_tests_ as *const TypedTestSuitePState_RegisteredTest;
        while !it.is_null() {
            if op_eq_i8_char_traits_i8_allocator_i8(test_name, (*it).name) {
                return it;
            }
            it = (*it).next;
        }
        std::ptr::null::<TypedTestSuitePState_RegisteredTest>()
    }
}

/// Skips to the first non-space char after the first comma in 'str';
/// returns NULL if no comma is found in 'str'.
#[cfg(feature = "testing")]
#[inline]
pub unsafe fn SkipComma(str_: *const i8) -> *const i8 {
    let mut comma = strchr_i8_ptr_i32_83a14(str_, b',' as i32);
    if comma.is_null() {
        return std::ptr::null::<i8>();
    }
    while IsSpace(*{
        comma = comma.add(1);
        comma
    }) {}
    comma
}

/// Returns the prefix of 'str' before the first comma in it; returns
/// the entire string if it contains no comma.
#[inline]
pub unsafe fn GetPrefixUntilComma(ret: *mut basic_string<i8>, str_: *const i8) {
    let comma = strchr_i8_ptr_i32_83a14(str_, b',' as i32);
    if comma.is_null() {
        <basic_string<i8>>::ctor_0(ret, str_, rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::ctor_const_i8_ptr_0(ret, str_, comma, rt::zeroed!(allocator<i8>));
    }
}

/// The default argument to the template below for the case when the user does
/// not provide a name generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultNameGenerator {
    pub _empty: u8,
}

impl DefaultNameGenerator {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetName(ret: *mut basic_string<i8>, i: i32) { StreamableToString_i32(ret, &raw const i); }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_00ead<T: Copy>(
    p1: internal_Types_02d3f<T>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_0848d<T: Copy, U: Copy>(
    p1: internal_Types_d7d49<T, U>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_00ead::<U>(
        rt::zeroed::<internal_Types_02d3f<U>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_3576b<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: internal_Types_07ba7<T, U, V, W, X, Y>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_8b92d::<U, V, W, X, Y>(
        rt::zeroed::<internal_Types_fc36b<U, V, W, X, Y>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_4c35d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_34443<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_e8791::<
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T,
        T2_4,
        T2_5,
    >(
        rt::zeroed::<internal_Types_7fff3<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(), result, i.wrapping_add(1)
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_5828d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_012b3<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_e52c5::<
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T,
        T2_4,
        T2_5,
    >(
        rt::zeroed::<internal_Types_d6cc7<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(), result, i.wrapping_add(1)
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_af2bd<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    p1: internal_Types_4b3c1<T, U, V, W>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_1c4a5::<U, V, W>(
        rt::zeroed::<internal_Types_c4e85<U, V, W>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_b8a19<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_e7ad7<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_d6a25::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
        rt::zeroed::<internal_Types_40e03<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_8212d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>(
    p1: internal_Types_18225<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_a26b3::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(
        rt::zeroed::<internal_Types_92f3f<U, V, W, X, Y, Z, T2, T2_2, T2_3>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_b720d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    p1: internal_Types_eb993<T, U, V, W, X, Y, Z, T2>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_52fc1::<U, V, W, X, Y, Z, T2>(
        rt::zeroed::<internal_Types_33b83<U, V, W, X, Y, Z, T2>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_96d17<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_042e3<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_5ef41::<
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T,
        T2_4,
        T2_5,
    >(
        rt::zeroed::<internal_Types_587f9<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(), result, i.wrapping_add(1)
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_a26b3<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    p1: internal_Types_92f3f<T, U, V, W, X, Y, Z, T2, T2_2>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_b720d::<U, V, W, X, Y, Z, T2, T2_2>(
        rt::zeroed::<internal_Types_eb993<U, V, W, X, Y, Z, T2, T2_2>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_5ef41<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_587f9<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_4c35d::<
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T,
        T2_4,
        T2_5,
    >(
        rt::zeroed::<internal_Types_34443<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(), result, i.wrapping_add(1)
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_52fc1<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    p1: internal_Types_33b83<T, U, V, W, X, Y, Z>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_3576b::<U, V, W, X, Y, Z>(
        rt::zeroed::<internal_Types_07ba7<U, V, W, X, Y, Z>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_8b92d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    p1: internal_Types_fc36b<T, U, V, W, X>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_af2bd::<U, V, W, X>(
        rt::zeroed::<internal_Types_4b3c1<U, V, W, X>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_e8791<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_7fff3<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_5828d::<
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T,
        T2_4,
        T2_5,
    >(
        rt::zeroed::<internal_Types_012b3<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(), result, i.wrapping_add(1)
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_e52c5<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: internal_Types_d6cc7<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_b8a19::<
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T,
        T2_4,
        T2_5,
    >(
        rt::zeroed::<internal_Types_e7ad7<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(), result, i.wrapping_add(1)
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_1c4a5<T: Copy, U: Copy, V: Copy>(
    p1: internal_Types_c4e85<T, U, V>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_0848d::<U, V>(
        rt::zeroed::<internal_Types_d7d49<U, V>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_d6a25<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
>(
    p1: internal_Types_40e03<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    result: *mut vector_string,
    i: i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        DefaultNameGenerator::GetName(t_1.p(), i);
        vector_string::__Cr_push_back_string_ref_206d1(result, t_1.live());
    }
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_8212d::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
        rt::zeroed::<internal_Types_18225<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn GenerateNames<T: Copy, U: Copy>(ret: *mut vector_string) {
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    internal_GenerateNamesRecursively_T_vector_string_ptr_i32_710_0848d::<T, U>(
        rt::zeroed::<internal_Types_d7d49<T, U>>(),
        ret,
        0,
    );
    core::mem::forget(_result);
}

/// TypeParameterizedTest<Fixture, TestSel, Types>::Register()
/// registers a list of type-parameterized tests with Google Test.  The
/// return value is insignificant - we just need to return something
/// such that we can call this function in a namespace scope.
///
/// Implementation note: The GTEST_TEMPLATE_ macro declares a template
/// template parameter.  It's defined in gtest-type-util.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TypeParameterizedTest_97c4b<Types> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Types>,
}

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_42a1 = internal_TypeParameterizedTest_97c4b<internal_Types_02d3f<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_HashingTest_8ef0 = internal_TypeParameterizedTest_97c4b<internal_Types_d7d49<f32, f64>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_FloatTyperTest_bc87 =
    internal_TypeParameterizedTest_97c4b<internal_Types_02d3f<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_WordTyperTest_5d9b =
    internal_TypeParameterizedTest_97c4b<internal_Types_02d3f<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_27ca =
    internal_TypeParameterizedTest_97c4b<internal_Types_d7d49<GroupSse2Polyfill, GroupPortableImpl>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_UtilsTest_c6c3 =
    internal_TypeParameterizedTest_97c4b<internal_Types_d7d49<isize, usize>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_SpanTest_25ba = internal_TypeParameterizedTest_97c4b<internal_Types_d7d49<u8, u16>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTest_d3d6 = internal_TypeParameterizedTest_97c4b<internal_Types_02d3f<basic_string<i8>>>;

/// The base case for the compile time recursion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TypeParameterizedTest_5692f {
    pub _empty: u8,
}

impl internal_TypeParameterizedTest_5692f {
    #[inline]
    pub unsafe fn Register(
        p1: *const i8,
        p2: *mut CodeLocation,
        p3: *const i8,
        p4: *const i8,
        p5: i32,
        p6: *const vector_string,
    ) -> bool {
        true
    }
}

/// Always returns false.
#[cfg(feature = "testing")]
#[inline]
pub unsafe fn AlwaysFalse() -> bool { !AlwaysTrue() }

/// A simple Linear Congruential Generator for generating random
/// numbers with a uniform distribution.  Unlike rand() and srand(), it
/// doesn't use global state (and therefore can't interfere with user
/// code).  Unlike rand_r(), it's portable.  An LCG isn't very random,
/// but it's good enough for our purposes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Random {
    pub state_: u32,
}

impl Random {
    pub const kMaxRange: u32 = 1 << 31;

    #[inline]
    pub unsafe fn new(seed: u32) -> Self { Self { state_: seed } }

    #[inline]
    pub unsafe fn Reseed(this: *mut Self, seed: u32) { (*this).state_ = seed; }
}

/// The relation between an NativeArray object (see below) and the
/// native array it represents.
/// We use 2 different structs to allow non-copyable types to be used, as long
/// as RelationToSourceReference() is passed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelationToSourceReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleConstructTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleElemBase<Derived, const I: usize, T> {
    pub value: T,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_FlatTuple_bool_bool_0 =
    FlatTupleElemBase<internal_FlatTuple_66f09<bool, FlatTupleBase_64b5>, 0, bool>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_FlatTuple_bool_bool_1 =
    FlatTupleElemBase<internal_FlatTuple_66f09<bool, FlatTupleBase_64b5>, 1, bool>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_6a80 = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 0, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_0e2a = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 1, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_1cf8 = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 2, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_b5aa = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 3, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_b479 = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 4, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_9db7 = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 5, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_c50a = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 6, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_fac3 = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 7, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_9b6f = FlatTupleElemBase<FlatTuple_i32_i32_i32_i32_1511, 8, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_FlatTuple_i32_i32_i32_0 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<i32, FlatTupleBase_888a>, 0, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_FlatTuple_i32_i32_i32_1 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<i32, FlatTupleBase_888a>, 1, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_FlatTuple_i32_i32_i32_2 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<i32, FlatTupleBase_888a>, 2, i32>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_6101 =
    FlatTupleElemBase<FlatTuple_SharedFlag_SharedFlag, 0, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_8215 =
    FlatTupleElemBase<FlatTuple_SharedFlag_SharedFlag, 1, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_59c9 = FlatTupleElemBase<internal_FlatTuple_6abb3<FlagAndName>, 0, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_e13e = FlatTupleElemBase<internal_FlatTuple_6abb3<FlagAndName>, 1, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_120c = FlatTupleElemBase<internal_FlatTuple_6abb3<FlagAndName>, 2, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_0cb0 = FlatTupleElemBase<internal_FlatTuple_6abb3<FlagAndName>, 3, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_63de = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 0, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_939c =
    FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 10, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_8b26 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 1, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_cda1 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 2, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_4c8c = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 3, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_2e00 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 4, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_0884 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 5, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_b718 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 6, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_ccb9 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 7, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_50c6 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 8, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_96a0 = FlatTupleElemBase<internal_FlatTuple_d9169<MachineType, MachineType>, 9, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_56d9 = FlatTupleElemBase<
    internal_FlatTuple_6abb3<MicrotaskQueueTestConfig, FlatTupleBase_a171>,
    0,
    MicrotaskQueueTestConfig,
>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_048d = FlatTupleElemBase<
    internal_FlatTuple_6abb3<MicrotaskQueueTestConfig, FlatTupleBase_a171>,
    1,
    MicrotaskQueueTestConfig,
>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_0cc9 = FlatTupleElemBase<
    internal_FlatTuple_6abb3<MicrotaskQueueTestConfig, FlatTupleBase_a171>,
    2,
    MicrotaskQueueTestConfig,
>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_9fb0 = FlatTupleElemBase<
    internal_FlatTuple_6abb3<MicrotaskQueueTestConfig, FlatTupleBase_a171>,
    3,
    MicrotaskQueueTestConfig,
>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_b590 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<Runtime_FunctionId>, 0, Runtime_FunctionId>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_243e =
    FlatTupleElemBase<internal_FlatTuple_9f48f<Runtime_FunctionId>, 1, Runtime_FunctionId>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_e673 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<Runtime_FunctionId>, 2, Runtime_FunctionId>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_2a47 =
    FlatTupleElemBase<internal_FlatTuple_66f09<WriteBarrierKind, FlatTupleBase_15f7>, 0, WriteBarrierKind>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_1649 =
    FlatTupleElemBase<internal_FlatTuple_66f09<WriteBarrierKind, FlatTupleBase_15f7>, 1, WriteBarrierKind>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_0eef =
    FlatTupleElemBase<internal_FlatTuple_66f09<AddressType, FlatTupleBase_7021>, 0, AddressType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_a47c =
    FlatTupleElemBase<internal_FlatTuple_66f09<AddressType, FlatTupleBase_7021>, 1, AddressType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_4906 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<CompileType, FlatTupleBase_f6db>, 0, CompileType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_fa62 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<CompileType, FlatTupleBase_f6db>, 1, CompileType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_9d78 =
    FlatTupleElemBase<internal_FlatTuple_9f48f<CompileType, FlatTupleBase_f6db>, 2, CompileType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_c277 = FlatTupleElemBase<FlatTuple_2b9d, 0, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_9d79 = FlatTupleElemBase<FlatTuple_2b9d, 10, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_f8db = FlatTupleElemBase<FlatTuple_2b9d, 11, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_7c5c = FlatTupleElemBase<FlatTuple_2b9d, 1, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_35cc = FlatTupleElemBase<FlatTuple_2b9d, 2, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_a965 = FlatTupleElemBase<FlatTuple_2b9d, 3, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_2e56 = FlatTupleElemBase<FlatTuple_2b9d, 4, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_e73e = FlatTupleElemBase<FlatTuple_2b9d, 5, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_fec8 = FlatTupleElemBase<FlatTuple_2b9d, 6, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_fdbd = FlatTupleElemBase<FlatTuple_2b9d, 7, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_d4f4 = FlatTupleElemBase<FlatTuple_2b9d, 8, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_05fd = FlatTupleElemBase<FlatTuple_2b9d, 9, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_92a2 = FlatTupleElemBase<FlatTuple_ca1e, 0, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_499e = FlatTupleElemBase<FlatTuple_ca1e, 10, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_0774 = FlatTupleElemBase<FlatTuple_ca1e, 1, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_4195 = FlatTupleElemBase<FlatTuple_ca1e, 2, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_97cd = FlatTupleElemBase<FlatTuple_ca1e, 3, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_13ef = FlatTupleElemBase<FlatTuple_ca1e, 4, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_e46c = FlatTupleElemBase<FlatTuple_ca1e, 5, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_3660 = FlatTupleElemBase<FlatTuple_ca1e, 6, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_9d7b = FlatTupleElemBase<FlatTuple_ca1e, 7, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_353d = FlatTupleElemBase<FlatTuple_ca1e, 8, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_11d8 = FlatTupleElemBase<FlatTuple_ca1e, 9, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_a10b =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 0, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_ed92 =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 1, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_6884 =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 2, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_f70a =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 3, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_901d =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 4, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_e2b0 =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 5, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_fb4d =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 6, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_d719 =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 7, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_3b7c =
    FlatTupleElemBase<internal_FlatTuple_38d85<IndependentValueType, IndependentHeapType>, 8, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_8f7f =
    FlatTupleElemBase<internal_FlatTuple_66f09<TrapHandlerStyle, FlatTupleBase_ac4b>, 0, TrapHandlerStyle>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBase_8b08 =
    FlatTupleElemBase<internal_FlatTuple_66f09<TrapHandlerStyle, FlatTupleBase_ac4b>, 1, TrapHandlerStyle>;

impl<Derived: Copy, const I: usize, Arg: Copy> FlatTupleElemBase<Derived, I, Arg> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, t: Arg) -> Self { Self { value: t, _of: std::marker::PhantomData } }
}

#[cfg(feature = "unittests")]
impl<const I: usize> FlatTupleElemBase<internal_FlatTuple_6abb3<FlagAndName>, I, FlagAndName> {
    #[inline]
    pub unsafe fn new_FlagAndName_ref(p1: FlatTupleConstructTag, t: *mut FlagAndName) -> Self {
        Self { value: *t, _of: std::marker::PhantomData }
    }
}

/// Analog to std::tuple but with different tradeoffs.
/// This class minimizes the template instantiation depth, thus allowing more
/// elements than std::tuple would. std::tuple has been seen to require an
/// instantiation depth of more than 10x the number of elements in some
/// implementations.
/// FlatTuple and ElemFromList are not recursive and have a fixed depth
/// regardless of T...
/// std::make_index_sequence, on the other hand, it is recursive but with an
/// instantiation depth of O(ln(N)).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FlatTuple_66f09<T0, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<T0>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FlatTuple_38d85<T0, T5, T = FlatTupleBase_a9f8> {
    pub base: T,
    pub _of: std::marker::PhantomData<(T0, T5)>,
}

#[cfg(feature = "unittests")]
pub type FlatTuple_i32_i32_i32_i32_1511 = internal_FlatTuple_38d85<i32, i32, FlatTupleBase_395a>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FlatTuple_9f48f<T0, T = FlatTupleBase_563e> {
    pub base: T,
    pub _of: std::marker::PhantomData<T0>,
}

#[cfg(feature = "unittests")]
pub type FlatTuple_SharedFlag_SharedFlag =
    internal_FlatTuple_66f09<StrongAlias<SharedFlagTag, bool>, FlatTupleBase_a441>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FlatTuple_6abb3<T0, T = FlatTupleBase_f06c> {
    pub base: T,
    pub _of: std::marker::PhantomData<T0>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FlatTuple_d9169<T0, T5, T = FlatTupleBase_cb6c> {
    pub base: T,
    pub _of: std::marker::PhantomData<(T0, T5)>,
}

#[cfg(feature = "unittests")]
pub type FlatTuple_ca1e = internal_FlatTuple_d9169<IndependentValueType, IndependentHeapType, FlatTupleBase_0f0a>;
