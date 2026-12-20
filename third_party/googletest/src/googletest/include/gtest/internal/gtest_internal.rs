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

use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::{add_move, add_move_str, basic_string, eq_str, strchr_str};
use crate::lib::vector::{VectorStringAllocator, VectorWasmType};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::swiss_hash_table_helpers::{GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill};
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::unittests::heap::base::active_system_pages_unittest::{
    ActiveSystemPagesTestAddFullBitsetTest, ActiveSystemPagesTestAddTest, ActiveSystemPagesTestAddUnalignedRangeTest,
    ActiveSystemPagesTestClearTest, ActiveSystemPagesTestReduceFullBitsetTest, ActiveSystemPagesTestReduceTest,
};
use crate::test_::unittests::heap::base::basic_slot_set_unittest::{
    BasicSlotSetInsertAndLookup1Test, BasicSlotSetInsertAndLookup2Test, BasicSlotSetIterateFromHalfwayTest,
    BasicSlotSetIterateTest, BasicSlotSetRemoveRangeTest, BasicSlotSetRemoveTest,
};
use crate::test_::unittests::heap::base::bytes_unittest::{
    BytesAndDurationTestClearTest, BytesAndDurationTestEmptyTest, BytesAndDurationTestInitialAsAverageTest,
    BytesAndDurationTestMakeBytesAndDurationTest, BytesAndDurationTestMaxSpeedTest, BytesAndDurationTestMinSpeedTest,
    BytesAndDurationTestRingBufferAverageTest, BytesAndDurationTestSelectedDurationTest,
    SmoothedBytesAndDurationUpdateTest, SmoothedBytesAndDurationZeroDeltaTest,
};
use crate::test_::unittests::heap::base::incremental_marking_schedule_unittest::{
    IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest,
    IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest, IncrementalMarkingScheduleTestEmptyStepDurationTest,
    IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest,
    IncrementalMarkingScheduleTestGetCurrentStepInfoTest,
    IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest,
    IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest,
};
use crate::test_::unittests::heap::base::worklist_unittest::{
    WorkListTestClearTest, WorkListTestCreateEmptyTest, WorkListTestFlushToGlobalPopSegmentTest,
    WorkListTestFlushToGlobalPushSegmentTest, WorkListTestGlobalUpdateNullTest, WorkListTestGlobalUpdateTest,
    WorkListTestLocalClearTest, WorkListTestLocalPushPopTest, WorkListTestLocalPushStaysPrivateTest,
    WorkListTestMergeGlobalPoolTest, WorkListTestMultipleSegmentsStolenTest, WorkListTestSegmentClearTest,
    WorkListTestSegmentCreateTest, WorkListTestSegmentIsEmptyTest, WorkListTestSegmentIsFullTest,
    WorkListTestSegmentPushPopTest, WorkListTestSegmentPushTest, WorkListTestSegmentUpdateFalseTest,
    WorkListTestSegmentUpdateTest, WorkListTestSingleSegmentStealTest,
};
use crate::test_::wasm_api_tests::callbacks::{
    WasmCapiCallbacksTestGCTest, WasmCapiCallbacksTestTrapTest, WasmCapiTestDirectCallCapiFunctionTest,
    WasmCapiTestDirectCallCapiFunctionWithManyArgsTest, WasmCapiTestFuncRefCallbackAndReturnTest,
    WasmCapiTestRecursionTest,
};
use crate::test_::wasm_api_tests::finalize::{WasmCapiTestCapiFunctionLifetimesTest, WasmCapiTestInstanceFinalizationTest};
use crate::test_::wasm_api_tests::globals::WasmCapiTestGlobalsTest;
use crate::test_::wasm_api_tests::hostref::WasmCapiTestHostRefTest;
use crate::test_::wasm_api_tests::memory::WasmCapiTestMemoryTest;
use crate::test_::wasm_api_tests::multi_return::WasmCapiTestMultiReturnTest;
use crate::test_::wasm_api_tests::reflect::WasmCapiTestReflectTest;
use crate::test_::wasm_api_tests::regressions::WasmCapiTestRegressionsTest;
use crate::test_::wasm_api_tests::serialize::WasmCapiTestSerializeTest;
use crate::test_::wasm_api_tests::startup_errors::WasmCapiTestStartupErrorsTest;
use crate::test_::wasm_api_tests::table::WasmCapiTestTableTest;
use crate::test_::wasm_api_tests::threads::{WasmCapiTestMultiStoresOneThreadTest, WasmCapiTestThreadsTest};
use crate::test_::wasm_api_tests::traps::WasmCapiTestTrapsTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::streamable_to_string;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, is_space, strip_trailing_spaces,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, is_true, make_and_register_test_info};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest::{
    HashingTestBitEqualToImpliesSameBitHashTestVtable, HashingTestBitEqualToTest,
    HashingTestEqualToImpliesSameHashCodeTest, HashingTestHashEqualsHashValueTest, HashingTestHashIsOkishTest,
    HashingTestHashIsStatelessTest, HashingTestHashSpanUsesHashRangeTest, HashingTestHashValueArrayUsesHashRangeTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{
    FloatTyperTestDivideTestVtable, FloatTyperTestSetWithSpecialsAndOverflowTest, WordTyperTestAddTestVtable,
    WordTyperTestWidenExponentialTestVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleIndependentValueType, get_type_id_f32, get_type_id_f64, get_type_id_float32_type,
    get_type_id_float64_type, get_type_id_group_portable_impl, get_type_id_group_sse2_impl,
    get_type_id_group_sse2_polyfill, get_type_id_i16_hashing_test, get_type_id_i16_utils_test,
    get_type_id_i32_hashing_test, get_type_id_i32_utils_test, get_type_id_i64_hashing_test, get_type_id_i64_utils_test,
    get_type_id_i8_hashing_test, get_type_id_i8_utils_test, get_type_id_isize_hashing_test,
    get_type_id_isize_utils_test, get_type_id_large, get_type_id_small, get_type_id_string_convert_json_to_cbor_test,
    get_type_id_u16_hashing_test, get_type_id_u16_span_test, get_type_id_u16_utils_test, get_type_id_u32_hashing_test,
    get_type_id_u32_utils_test, get_type_id_u64_hashing_test, get_type_id_u64_utils_test, get_type_id_u8_hashing_test,
    get_type_id_u8_span_test, get_type_id_u8_utils_test, get_type_id_u8_vector_convert_json_to_cbor_test,
    get_type_id_usize_hashing_test, get_type_id_usize_utils_test, get_type_id_word32_type, get_type_id_word64_type,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable,
    MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable,
    MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable, MinorGCTestForTypeMinorCollectionTest,
    MinorGCTestForTypeOldObjectIsNotVisitedTestVtable, MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest,
    MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest,
    MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable, MinorGCTestForTypeStickyBitsTestVtable,
    SimpleGCedVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::WithUnifiedHeapVtable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_utils::WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::WithInnerPointerResolutionMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{SharedHeapTestBase, StateWithHandle, StateWithRawPointer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_hash_table_helpers_unittest::{
    SwissTableGroupTestEmptyGroupTest, SwissTableGroupTestMatchEmptyTestVtable, SwissTableGroupTestMatchTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithDefaultPlatformMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixinSharedHeapEmptyTestPlatform, WithIsolateMixinTestJSSharedMemoryWithPlatform,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin, WithIsolateScopeMixinVtable,
    WithZoneMixin,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::utils::utils_unittest::{UtilsTestSaturateAddTestVtable, UtilsTestSaturateSubTestVtable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::FunctionBodyDecoderTestBase;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
#[cfg(feature = "unittests")]
use crate::testing::gtest_support;
#[cfg(feature = "unittests")]
use crate::testing::gtest_support::{
    get_type_name_f32, get_type_name_f64, get_type_name_i16, get_type_name_i32, get_type_name_i64, get_type_name_isize,
    get_type_name_u16, get_type_name_u32, get_type_name_u64, get_type_name_u8, get_type_name_usize,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    Types, TypesF32, TypesFloat64Type, TypesGroupSse2Polyfill, TypesI16, TypesI16F32, TypesI16I64F32, TypesI32,
    TypesI32F32, TypesI64, TypesI8, TypesI8F32, TypesIsize, TypesIsizeF32, TypesLarge, TypesString, TypesU16,
    TypesU16F32, TypesU16I64F32, TypesU32, TypesU32F32, TypesU64, TypesU64F32, TypesU8, TypesU8F32, TypesU8I64F32,
    TypesUsizeF32, TypesWord64Type, Types_10, Types_11, Types_12, Types_13, Types_14, Types_15, Types_16, Types_17,
    Types_18, Types_2, Types_3, Types_4, Types_5, Types_6, Types_7, Types_8, Types_9, get_type_name,
};
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::cbor_test::AppendString8EntryToMapTestAppendThreeEntriesTestVtable;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::json_test::{
    ConvertJSONToCBORTestRoundTripValidJson16Test, ConvertJSONToCBORTestRoundTripValidJsonTest,
};
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::span_test::{
    SpanTestEmptyTestVtable, SpanTestFiveItemsTestVtable, SpanTestSingleItemTestVtable,
};

/// Returns the optimal edits to go from 'left' to 'right'.
/// All edits cost the same, with replace having lower priority than
/// add/remove.
/// Simple implementation of the Wagner-Fischer algorithm.
/// See https://en.wikipedia.org/wiki/Wagner-Fischer_algorithm
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditType {
    Match,
    Add,
    Remove,
    Replace,
}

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
    pub bits: T,
    pub _of: std::marker::PhantomData<RawType>,
}

impl FloatingPoint<f64, usize> {
    // Constants.

    /// # of bits in a number.
    pub const BIT_COUNT: usize = 8 * size_of::<f64>();

    /// # of fraction bits in a number.
    pub const FRACTION_BIT_COUNT: usize = 53 - 1;

    /// # of exponent bits in a number.
    pub const EXPONENT_BIT_COUNT: usize = Self::BIT_COUNT - 1 - Self::FRACTION_BIT_COUNT;

    /// The mask for the sign bit.
    pub const SIGN_BIT_MASK: usize = 1 << (Self::BIT_COUNT - 1);

    /// The mask for the fraction bits.
    pub const FRACTION_BIT_MASK: usize = !0 >> (Self::EXPONENT_BIT_COUNT + 1);

    /// The mask for the exponent bits.
    pub const EXPONENT_BIT_MASK: usize = !(Self::SIGN_BIT_MASK | Self::FRACTION_BIT_MASK);

    /// Returns the exponent bits of this number.
    #[inline]
    pub unsafe fn exponent_bits(self) -> usize { Self::EXPONENT_BIT_MASK & self.bits }

    /// Returns the fraction bits of this number.
    #[inline]
    pub unsafe fn fraction_bits(self) -> usize { Self::FRACTION_BIT_MASK & self.bits }

    /// Returns true if and only if this is NAN (not a number).
    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        // It's a NAN if the exponent bits are all ones and the fraction
        // bits are not entirely zeros.
        self.exponent_bits() == Self::EXPONENT_BIT_MASK && self.fraction_bits() != 0
    }

    /// Returns true if and only if this number is at most MAX_ULPS ULP's away
    /// from rhs.  In particular, this function:
    ///
    ///   - returns false if either number is (or both are) NAN.
    ///   - treats really large numbers as almost equal to infinity.
    ///   - thinks +0.0 and -0.0 are 0 ULP's apart.
    #[inline]
    pub unsafe fn almost_equals(self, rhs: *const Self) -> bool {
        // The IEEE standard says that any comparison operation involving
        // a NAN must return false.
        if self.is_nan() || (*rhs).is_nan() {
            return false;
        }
        Self::distance_between_sign_and_magnitude_numbers(self.bits, (*rhs).bits) <= MAX_ULPS as usize
    }

    /// Converts an integer from the sign-and-magnitude representation to
    /// the biased representation.  More precisely, let N be 2 to the
    /// power of (BIT_COUNT - 1), an integer x is represented by the
    /// unsigned number x + N.
    ///
    /// For instance,
    ///
    ///   -N + 1 (the most negative number representable using
    ///          sign-and-magnitude) is represented by 1;
    ///   0      is represented by N; and
    ///   N - 1  (the biggest number representable using
    ///          sign-and-magnitude) is represented by 2N - 1.
    ///
    /// Read https://en.wikipedia.org/wiki/Signed_number_representations
    /// for more details on signed number representations.
    #[inline]
    pub unsafe fn sign_and_magnitude_to_biased(sam: usize) -> usize {
        if (Self::SIGN_BIT_MASK & sam) != 0 {
            // sam represents a negative number.
            (!sam).wrapping_add(1)
        } else {
            // sam represents a positive number.
            Self::SIGN_BIT_MASK | sam
        }
    }

    /// Given two numbers in the sign-and-magnitude representation,
    /// returns the distance between them as an unsigned number.
    #[inline]
    pub unsafe fn distance_between_sign_and_magnitude_numbers(sam1: usize, sam2: usize) -> usize {
        let biased1 = Self::sign_and_magnitude_to_biased(sam1);
        let biased2 = Self::sign_and_magnitude_to_biased(sam2);
        if biased1 >= biased2 { biased1.wrapping_sub(biased2) } else { biased2.wrapping_sub(biased1) }
    }
}

impl FloatingPoint<f32> {
    pub const BIT_COUNT: usize = 8 * size_of::<f32>();

    pub const FRACTION_BIT_COUNT: usize = 24 - 1;

    pub const EXPONENT_BIT_COUNT: usize = Self::BIT_COUNT - 1 - Self::FRACTION_BIT_COUNT;

    pub const SIGN_BIT_MASK: u32 = 1 << (Self::BIT_COUNT - 1);

    pub const FRACTION_BIT_MASK: u32 = !0 >> (Self::EXPONENT_BIT_COUNT + 1);

    pub const EXPONENT_BIT_MASK: u32 = !(Self::SIGN_BIT_MASK | Self::FRACTION_BIT_MASK);

    #[inline]
    pub unsafe fn exponent_bits(self) -> u32 { Self::EXPONENT_BIT_MASK & self.bits }

    #[inline]
    pub unsafe fn fraction_bits(self) -> u32 { Self::FRACTION_BIT_MASK & self.bits }

    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        // It's a NAN if the exponent bits are all ones and the fraction
        // bits are not entirely zeros.
        self.exponent_bits() == Self::EXPONENT_BIT_MASK && self.fraction_bits() != 0
    }

    #[inline]
    pub unsafe fn almost_equals(self, rhs: *const Self) -> bool {
        // The IEEE standard says that any comparison operation involving
        // a NAN must return false.
        if self.is_nan() || (*rhs).is_nan() {
            return false;
        }
        Self::distance_between_sign_and_magnitude_numbers(self.bits, (*rhs).bits) <= MAX_ULPS
    }

    #[inline]
    pub unsafe fn sign_and_magnitude_to_biased(sam: u32) -> u32 {
        if (Self::SIGN_BIT_MASK & sam) != 0 {
            // sam represents a negative number.
            (!sam).wrapping_add(1)
        } else {
            // sam represents a positive number.
            Self::SIGN_BIT_MASK | sam
        }
    }

    #[inline]
    pub unsafe fn distance_between_sign_and_magnitude_numbers(sam1: u32, sam2: u32) -> u32 {
        let biased1 = Self::sign_and_magnitude_to_biased(sam1);
        let biased2 = Self::sign_and_magnitude_to_biased(sam2);
        if biased1 >= biased2 { biased1.wrapping_sub(biased2) } else { biased2.wrapping_sub(biased1) }
    }
}

/// How many ULP's (Units in the Last Place) we want to tolerate when
/// comparing two numbers.  The larger the value, the more error we
/// allow.  A 0 value means that two numbers must be exactly the same
/// to be considered equal.
///
/// The maximum error of a single floating-point operation is 0.5
/// units in the last place.  On Intel CPU's, all floating-point
/// calculations are done with 80-bit precision, while double has 64
/// bits.  Therefore, 4 should be enough for ordinary use.
///
/// See the following article for more details on ULP:
/// https://randomascii.wordpress.com/2012/02/25/comparing-floating-point-numbers-2012-edition/
pub const MAX_ULPS: u32 = 4;

impl<RawType: Copy, T: Copy> FloatingPoint<RawType, T> {
    /// Constructs a FloatingPoint from a raw floating-point number.
    ///
    /// On an Intel CPU, passing a non-normalized NAN (Not a Number)
    /// around may change its bits, although the new value is guaranteed
    /// to be also a NAN.  Therefore, don't expect this constructor to
    /// preserve the bits in x when x is a NAN.
    #[inline]
    pub unsafe fn new(x: RawType) -> Self { Self { bits: rt::bit_cast(x), _of: std::marker::PhantomData } }
}

pub static TYPE_ID_HELPER_DUMMY_INCREMENTAL_MARKING_SCHEDULE_TEST: rt::Global<bool> = rt::Global::new(false);

pub static TYPE_ID_HELPER_DUMMY_TEST: rt::Global<bool> = rt::Global::new(false);

pub static TYPE_ID_HELPER_DUMMY_FAILURE_TEST: rt::Global<bool> = rt::Global::new(false);

pub static TYPE_ID_HELPER_DUMMY_WASM_CAPI_CALLBACKS_TEST: rt::Global<bool> = rt::Global::new(false);

pub static TYPE_ID_HELPER_DUMMY_WASM_CAPI_TEST: rt::Global<bool> = rt::Global::new(false);

/// get_type_id<T>() returns the ID of type T.  Different values will be
/// returned for different types.  Calling the function twice with the
/// same type argument is guaranteed to return the same ID.
pub unsafe fn get_type_id_incremental_marking_schedule_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_INCREMENTAL_MARKING_SCHEDULE_TEST.p() as *const rt::c_void
}

pub unsafe fn get_type_id_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_TEST.p() as *const rt::c_void
}

pub unsafe fn get_type_id_failure_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_FAILURE_TEST.p() as *const rt::c_void
}

pub unsafe fn get_type_id_wasm_capi_callbacks_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_WASM_CAPI_CALLBACKS_TEST.p() as *const rt::c_void
}

pub unsafe fn get_type_id_wasm_capi_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_WASM_CAPI_TEST.p() as *const rt::c_void
}

/// Defines the abstract factory interface that creates instances
/// of a Test object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryBase {
    pub vptr: *const rt::Table,
}

impl TestFactoryBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    pub unsafe fn create_test_by_pointer(p0: *mut Self) -> *mut Test {
        ((**(p0 as *const *const TestFactoryBaseVtable)).create_test)(p0)
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TEST_FACTORY_BASE_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryBaseVtable {
    pub destroy: unsafe fn(*mut TestFactoryBase),
    pub delete: unsafe fn(*mut TestFactoryBase),
    pub create_test: unsafe fn(*mut TestFactoryBase) -> *mut Test,
}

pub static TEST_FACTORY_BASE_VTABLE: rt::Const<(rt::VTable<TestFactoryBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryBaseVtable {
        destroy: TestFactoryBase::destroy,
        delete: |p0| unsafe {
            TestFactoryBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: |p0| rt::pure_virtual(),
    },
},));

/// This class provides implementation of TestFactoryBase interface.
/// It is used in TEST and TEST_F macros.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImplVtable<TestClass> {
    pub base: TestFactoryBase,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeGenerationalBarrierDeferredTracingTest =
    TestFactoryImplVtable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<131072>>>;

pub trait New_13: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeGenerationalBarrierDeferredTracingTest =
    TestFactoryImplVtable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<64>>>;

pub trait New_16: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest =
    TestFactoryImplVtable<
        MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<131072>>,
    >;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest =
    TestFactoryImplVtable<
        MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<64>>,
    >;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest = TestFactoryImplVtable<
    MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<131072>>,
>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest =
    TestFactoryImplVtable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeMinorCollectionTest =
    TestFactoryImplVtable<MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeMinorCollectionTest =
    TestFactoryImplVtable<MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeOldObjectIsNotVisitedTest =
    TestFactoryImplVtable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeOldObjectIsNotVisitedTest =
    TestFactoryImplVtable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest =
    TestFactoryImplVtable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest =
    TestFactoryImplVtable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest =
    TestFactoryImplVtable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest =
    TestFactoryImplVtable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest = TestFactoryImplVtable<
    MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<131072>>,
>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest =
    TestFactoryImplVtable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplLargeMinorGCTestForTypeStickyBitsTest =
    TestFactoryImplVtable<MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplSmallMinorGCTestForTypeStickyBitsTest =
    TestFactoryImplVtable<MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<64>>>;

impl TestFactoryImplVtable<ActiveSystemPagesTestAddFullBitsetTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_add_full_bitset_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_active_system_pages_test_add_full_bitset_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_active_system_pages_test_add_full_bitset_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<ActiveSystemPagesTestAddFullBitsetTest>())
            as *mut ActiveSystemPagesTestAddFullBitsetTest;
        ActiveSystemPagesTestAddFullBitsetTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<ActiveSystemPagesTestAddUnalignedRangeTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_add_unaligned_range_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_active_system_pages_test_add_unaligned_range_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_active_system_pages_test_add_unaligned_range_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<ActiveSystemPagesTestAddUnalignedRangeTest>())
            as *mut ActiveSystemPagesTestAddUnalignedRangeTest;
        ActiveSystemPagesTestAddUnalignedRangeTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<ActiveSystemPagesTestAddTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_add_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_active_system_pages_test_add_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_active_system_pages_test_add_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<ActiveSystemPagesTestAddTest>()) as *mut ActiveSystemPagesTestAddTest;
        ActiveSystemPagesTestAddTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<ActiveSystemPagesTestClearTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_active_system_pages_test_clear_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_active_system_pages_test_clear_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<ActiveSystemPagesTestClearTest>()) as *mut ActiveSystemPagesTestClearTest;
        ActiveSystemPagesTestClearTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<ActiveSystemPagesTestReduceFullBitsetTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_reduce_full_bitset_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_active_system_pages_test_reduce_full_bitset_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_active_system_pages_test_reduce_full_bitset_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<ActiveSystemPagesTestReduceFullBitsetTest>())
            as *mut ActiveSystemPagesTestReduceFullBitsetTest;
        ActiveSystemPagesTestReduceFullBitsetTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<ActiveSystemPagesTestReduceTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_reduce_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_active_system_pages_test_reduce_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_active_system_pages_test_reduce_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<ActiveSystemPagesTestReduceTest>()) as *mut ActiveSystemPagesTestReduceTest;
        ActiveSystemPagesTestReduceTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BasicSlotSetInsertAndLookup1Test> {
    #[inline]
    pub unsafe fn new_basic_slot_set_insert_and_lookup1_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_slot_set_insert_and_lookup1_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_basic_slot_set_insert_and_lookup1_test(this: *mut Self) -> *mut Test {
        let p =
            rt::operator_new(size_of::<BasicSlotSetInsertAndLookup1Test>()) as *mut BasicSlotSetInsertAndLookup1Test;
        BasicSlotSetInsertAndLookup1Test::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BasicSlotSetInsertAndLookup2Test> {
    #[inline]
    pub unsafe fn new_basic_slot_set_insert_and_lookup2_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_slot_set_insert_and_lookup2_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_basic_slot_set_insert_and_lookup2_test(this: *mut Self) -> *mut Test {
        let p =
            rt::operator_new(size_of::<BasicSlotSetInsertAndLookup2Test>()) as *mut BasicSlotSetInsertAndLookup2Test;
        BasicSlotSetInsertAndLookup2Test::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BasicSlotSetIterateFromHalfwayTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_iterate_from_halfway_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_slot_set_iterate_from_halfway_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_basic_slot_set_iterate_from_halfway_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BasicSlotSetIterateFromHalfwayTest>())
            as *mut BasicSlotSetIterateFromHalfwayTest;
        BasicSlotSetIterateFromHalfwayTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BasicSlotSetIterateTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_iterate_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_slot_set_iterate_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_basic_slot_set_iterate_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BasicSlotSetIterateTest>()) as *mut BasicSlotSetIterateTest;
        BasicSlotSetIterateTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BasicSlotSetRemoveRangeTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_remove_range_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_slot_set_remove_range_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_basic_slot_set_remove_range_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BasicSlotSetRemoveRangeTest>()) as *mut BasicSlotSetRemoveRangeTest;
        BasicSlotSetRemoveRangeTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BasicSlotSetRemoveTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_remove_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_slot_set_remove_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_basic_slot_set_remove_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BasicSlotSetRemoveTest>()) as *mut BasicSlotSetRemoveTest;
        BasicSlotSetRemoveTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestClearTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_clear_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_clear_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BytesAndDurationTestClearTest>()) as *mut BytesAndDurationTestClearTest;
        BytesAndDurationTestClearTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestEmptyTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_empty_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_empty_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_empty_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BytesAndDurationTestEmptyTest>()) as *mut BytesAndDurationTestEmptyTest;
        BytesAndDurationTestEmptyTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestInitialAsAverageTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_initial_as_average_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_initial_as_average_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_initial_as_average_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BytesAndDurationTestInitialAsAverageTest>())
            as *mut BytesAndDurationTestInitialAsAverageTest;
        BytesAndDurationTestInitialAsAverageTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestMakeBytesAndDurationTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_make_bytes_and_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_make_bytes_and_duration_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_make_bytes_and_duration_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BytesAndDurationTestMakeBytesAndDurationTest>())
            as *mut BytesAndDurationTestMakeBytesAndDurationTest;
        BytesAndDurationTestMakeBytesAndDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestMaxSpeedTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_max_speed_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_max_speed_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_max_speed_test(this: *mut Self) -> *mut Test {
        let p =
            rt::operator_new(size_of::<BytesAndDurationTestMaxSpeedTest>()) as *mut BytesAndDurationTestMaxSpeedTest;
        BytesAndDurationTestMaxSpeedTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestMinSpeedTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_min_speed_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_min_speed_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_min_speed_test(this: *mut Self) -> *mut Test {
        let p =
            rt::operator_new(size_of::<BytesAndDurationTestMinSpeedTest>()) as *mut BytesAndDurationTestMinSpeedTest;
        BytesAndDurationTestMinSpeedTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestRingBufferAverageTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_ring_buffer_average_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_ring_buffer_average_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_ring_buffer_average_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BytesAndDurationTestRingBufferAverageTest>())
            as *mut BytesAndDurationTestRingBufferAverageTest;
        BytesAndDurationTestRingBufferAverageTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<BytesAndDurationTestSelectedDurationTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_selected_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytes_and_duration_test_selected_duration_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_bytes_and_duration_test_selected_duration_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<BytesAndDurationTestSelectedDurationTest>())
            as *mut BytesAndDurationTestSelectedDurationTest;
        BytesAndDurationTestSelectedDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test()
    -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test(
        this: *mut Self,
    ) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<
            IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
        >()) as *mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest;
        IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test(
        this: *mut Self,
    ) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>())
            as *mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest;
        IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_behind_schedule_returns_delta_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_behind_schedule_returns_delta_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_behind_schedule_returns_delta_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>())
            as *mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest;
        IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestEmptyStepDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_empty_step_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_empty_step_duration_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_empty_step_duration_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestEmptyStepDurationTest>())
            as *mut IncrementalMarkingScheduleTestEmptyStepDurationTest;
        IncrementalMarkingScheduleTestEmptyStepDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_first_step_returns_default_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_first_step_returns_default_duration_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_first_step_returns_default_duration_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>())
            as *mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest;
        IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestGetCurrentStepInfoTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_get_current_step_info_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_get_current_step_info_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_get_current_step_info_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>())
            as *mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest;
        IncrementalMarkingScheduleTestGetCurrentStepInfoTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test(
        this: *mut Self,
    ) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>())
            as *mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest;
        IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test(
        this: *mut Self,
    ) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>())
            as *mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest;
        IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<SmoothedBytesAndDurationUpdateTest> {
    #[inline]
    pub unsafe fn new_smoothed_bytes_and_duration_update_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_smoothed_bytes_and_duration_update_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_smoothed_bytes_and_duration_update_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<SmoothedBytesAndDurationUpdateTest>())
            as *mut SmoothedBytesAndDurationUpdateTest;
        SmoothedBytesAndDurationUpdateTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<SmoothedBytesAndDurationZeroDeltaTest> {
    #[inline]
    pub unsafe fn new_smoothed_bytes_and_duration_zero_delta_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_smoothed_bytes_and_duration_zero_delta_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_smoothed_bytes_and_duration_zero_delta_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<SmoothedBytesAndDurationZeroDeltaTest>())
            as *mut SmoothedBytesAndDurationZeroDeltaTest;
        SmoothedBytesAndDurationZeroDeltaTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestClearTest> {
    #[inline]
    pub unsafe fn new_work_list_test_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_clear_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_clear_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestClearTest>()) as *mut WorkListTestClearTest;
        WorkListTestClearTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestCreateEmptyTest> {
    #[inline]
    pub unsafe fn new_work_list_test_create_empty_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_create_empty_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_create_empty_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestCreateEmptyTest>()) as *mut WorkListTestCreateEmptyTest;
        WorkListTestCreateEmptyTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestFlushToGlobalPopSegmentTest> {
    #[inline]
    pub unsafe fn new_work_list_test_flush_to_global_pop_segment_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_flush_to_global_pop_segment_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_flush_to_global_pop_segment_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestFlushToGlobalPopSegmentTest>())
            as *mut WorkListTestFlushToGlobalPopSegmentTest;
        WorkListTestFlushToGlobalPopSegmentTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestFlushToGlobalPushSegmentTest> {
    #[inline]
    pub unsafe fn new_work_list_test_flush_to_global_push_segment_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_flush_to_global_push_segment_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_flush_to_global_push_segment_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestFlushToGlobalPushSegmentTest>())
            as *mut WorkListTestFlushToGlobalPushSegmentTest;
        WorkListTestFlushToGlobalPushSegmentTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestGlobalUpdateNullTest> {
    #[inline]
    pub unsafe fn new_work_list_test_global_update_null_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_global_update_null_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_global_update_null_test(this: *mut Self) -> *mut Test {
        let p =
            rt::operator_new(size_of::<WorkListTestGlobalUpdateNullTest>()) as *mut WorkListTestGlobalUpdateNullTest;
        WorkListTestGlobalUpdateNullTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestGlobalUpdateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_global_update_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_global_update_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_global_update_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestGlobalUpdateTest>()) as *mut WorkListTestGlobalUpdateTest;
        WorkListTestGlobalUpdateTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestLocalClearTest> {
    #[inline]
    pub unsafe fn new_work_list_test_local_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_local_clear_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_local_clear_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestLocalClearTest>()) as *mut WorkListTestLocalClearTest;
        WorkListTestLocalClearTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestLocalPushPopTest> {
    #[inline]
    pub unsafe fn new_work_list_test_local_push_pop_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_local_push_pop_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_local_push_pop_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestLocalPushPopTest>()) as *mut WorkListTestLocalPushPopTest;
        WorkListTestLocalPushPopTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestLocalPushStaysPrivateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_local_push_stays_private_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_local_push_stays_private_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_local_push_stays_private_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestLocalPushStaysPrivateTest>())
            as *mut WorkListTestLocalPushStaysPrivateTest;
        WorkListTestLocalPushStaysPrivateTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestMergeGlobalPoolTest> {
    #[inline]
    pub unsafe fn new_work_list_test_merge_global_pool_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_merge_global_pool_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_merge_global_pool_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestMergeGlobalPoolTest>()) as *mut WorkListTestMergeGlobalPoolTest;
        WorkListTestMergeGlobalPoolTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestMultipleSegmentsStolenTest> {
    #[inline]
    pub unsafe fn new_work_list_test_multiple_segments_stolen_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_multiple_segments_stolen_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_multiple_segments_stolen_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestMultipleSegmentsStolenTest>())
            as *mut WorkListTestMultipleSegmentsStolenTest;
        WorkListTestMultipleSegmentsStolenTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentClearTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_clear_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_clear_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentClearTest>()) as *mut WorkListTestSegmentClearTest;
        WorkListTestSegmentClearTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentCreateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_create_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_create_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_create_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentCreateTest>()) as *mut WorkListTestSegmentCreateTest;
        WorkListTestSegmentCreateTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentIsEmptyTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_is_empty_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_is_empty_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_is_empty_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentIsEmptyTest>()) as *mut WorkListTestSegmentIsEmptyTest;
        WorkListTestSegmentIsEmptyTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentIsFullTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_is_full_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_is_full_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_is_full_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentIsFullTest>()) as *mut WorkListTestSegmentIsFullTest;
        WorkListTestSegmentIsFullTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentPushPopTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_push_pop_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_push_pop_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_push_pop_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentPushPopTest>()) as *mut WorkListTestSegmentPushPopTest;
        WorkListTestSegmentPushPopTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentPushTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_push_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_push_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_push_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentPushTest>()) as *mut WorkListTestSegmentPushTest;
        WorkListTestSegmentPushTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentUpdateFalseTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_update_false_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_update_false_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_update_false_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentUpdateFalseTest>())
            as *mut WorkListTestSegmentUpdateFalseTest;
        WorkListTestSegmentUpdateFalseTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSegmentUpdateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_update_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_segment_update_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_segment_update_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSegmentUpdateTest>()) as *mut WorkListTestSegmentUpdateTest;
        WorkListTestSegmentUpdateTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WorkListTestSingleSegmentStealTest> {
    #[inline]
    pub unsafe fn new_work_list_test_single_segment_steal_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_work_list_test_single_segment_steal_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_work_list_test_single_segment_steal_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WorkListTestSingleSegmentStealTest>())
            as *mut WorkListTestSingleSegmentStealTest;
        WorkListTestSingleSegmentStealTest::construct(p);
        p as *mut Test
    }
}

pub trait New_6: Sized {
    unsafe fn new() -> Self;
}

pub trait New_8: Sized {
    unsafe fn new() -> Self;
}

pub trait New_4: Sized {
    unsafe fn new() -> Self;
}

pub trait New_17: Sized {
    unsafe fn new() -> Self;
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New_7: Sized {
    unsafe fn new() -> Self;
}

pub trait New_11: Sized {
    unsafe fn new() -> Self;
}

pub trait New_9: Sized {
    unsafe fn new() -> Self;
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

pub trait New_14: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait New_5: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplFloat32TypeFloatTyperTestDivideTest =
    TestFactoryImplVtable<FloatTyperTestDivideTestVtable<FloatType<32>>>;

pub trait New_33: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplFloat64TypeFloatTyperTestDivideTest =
    TestFactoryImplVtable<FloatTyperTestDivideTestVtable<FloatType<64>>>;

pub trait New_28: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplFloat32TypeFloatTyperTestSetWithSpecialsAndOverflowTest =
    TestFactoryImplVtable<FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplFloat64TypeFloatTyperTestSetWithSpecialsAndOverflowTest =
    TestFactoryImplVtable<FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplWord32TypeWordTyperTestAddTest =
    TestFactoryImplVtable<WordTyperTestAddTestVtable<WordType<32>>>;

pub trait New_34: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplWord64TypeWordTyperTestAddTest =
    TestFactoryImplVtable<WordTyperTestAddTestVtable<WordType<64>>>;

pub trait New_29: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplWord32TypeWordTyperTestWidenExponentialTest =
    TestFactoryImplVtable<WordTyperTestWidenExponentialTestVtable<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplWord64TypeWordTyperTestWidenExponentialTest =
    TestFactoryImplVtable<WordTyperTestWidenExponentialTestVtable<WordType<64>>>;

pub trait New_23: Sized {
    unsafe fn new() -> Self;
}

pub trait New_30: Sized {
    unsafe fn new() -> Self;
}

pub trait New_25: Sized {
    unsafe fn new() -> Self;
}

pub trait New_15: Sized {
    unsafe fn new() -> Self;
}

pub trait New_26: Sized {
    unsafe fn new() -> Self;
}

pub trait New_10: Sized {
    unsafe fn new() -> Self;
}

pub trait New_19: Sized {
    unsafe fn new() -> Self;
}

pub trait New_22: Sized {
    unsafe fn new() -> Self;
}

pub trait New_21: Sized {
    unsafe fn new() -> Self;
}

pub trait New_12: Sized {
    unsafe fn new() -> Self;
}

pub trait New_24: Sized {
    unsafe fn new() -> Self;
}

pub trait New_20: Sized {
    unsafe fn new() -> Self;
}

pub trait New_18: Sized {
    unsafe fn new() -> Self;
}

impl TestFactoryImplVtable<WasmCapiCallbacksTestGCTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_callbacks_test_gc_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_callbacks_test_gc_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_callbacks_test_gc_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiCallbacksTestGCTest>()) as *mut WasmCapiCallbacksTestGCTest;
        WasmCapiCallbacksTestGCTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiCallbacksTestTrapTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_callbacks_test_trap_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_callbacks_test_trap_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_callbacks_test_trap_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiCallbacksTestTrapTest>()) as *mut WasmCapiCallbacksTestTrapTest;
        WasmCapiCallbacksTestTrapTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestCapiFunctionLifetimesTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_capi_function_lifetimes_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_capi_function_lifetimes_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_capi_function_lifetimes_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestCapiFunctionLifetimesTest>())
            as *mut WasmCapiTestCapiFunctionLifetimesTest;
        WasmCapiTestCapiFunctionLifetimesTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_direct_call_capi_function_with_many_args_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_direct_call_capi_function_with_many_args_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_direct_call_capi_function_with_many_args_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>())
            as *mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest;
        WasmCapiTestDirectCallCapiFunctionWithManyArgsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_direct_call_capi_function_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_direct_call_capi_function_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_direct_call_capi_function_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestDirectCallCapiFunctionTest>())
            as *mut WasmCapiTestDirectCallCapiFunctionTest;
        WasmCapiTestDirectCallCapiFunctionTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestFuncRefCallbackAndReturnTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_func_ref_callback_and_return_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_func_ref_callback_and_return_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_func_ref_callback_and_return_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestFuncRefCallbackAndReturnTest>())
            as *mut WasmCapiTestFuncRefCallbackAndReturnTest;
        WasmCapiTestFuncRefCallbackAndReturnTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestGlobalsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_globals_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_GLOBALS_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_globals_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_globals_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestGlobalsTest>()) as *mut WasmCapiTestGlobalsTest;
        WasmCapiTestGlobalsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestHostRefTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_host_ref_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_HOST_REF_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_host_ref_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_host_ref_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestHostRefTest>()) as *mut WasmCapiTestHostRefTest;
        WasmCapiTestHostRefTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestInstanceFinalizationTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_instance_finalization_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_instance_finalization_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_instance_finalization_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestInstanceFinalizationTest>())
            as *mut WasmCapiTestInstanceFinalizationTest;
        WasmCapiTestInstanceFinalizationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestMemoryTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_memory_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_memory_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_memory_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestMemoryTest>()) as *mut WasmCapiTestMemoryTest;
        WasmCapiTestMemoryTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestMultiReturnTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_multi_return_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_multi_return_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_multi_return_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestMultiReturnTest>()) as *mut WasmCapiTestMultiReturnTest;
        WasmCapiTestMultiReturnTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestMultiStoresOneThreadTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_multi_stores_one_thread_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_multi_stores_one_thread_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_multi_stores_one_thread_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestMultiStoresOneThreadTest>())
            as *mut WasmCapiTestMultiStoresOneThreadTest;
        WasmCapiTestMultiStoresOneThreadTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestRecursionTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_recursion_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_RECURSION_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_recursion_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_recursion_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestRecursionTest>()) as *mut WasmCapiTestRecursionTest;
        WasmCapiTestRecursionTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestReflectTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_reflect_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_REFLECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_reflect_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_reflect_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestReflectTest>()) as *mut WasmCapiTestReflectTest;
        WasmCapiTestReflectTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestRegressionsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_regressions_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_regressions_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_regressions_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestRegressionsTest>()) as *mut WasmCapiTestRegressionsTest;
        WasmCapiTestRegressionsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestSerializeTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_serialize_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_serialize_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_serialize_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestSerializeTest>()) as *mut WasmCapiTestSerializeTest;
        WasmCapiTestSerializeTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestStartupErrorsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_startup_errors_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_startup_errors_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_startup_errors_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestStartupErrorsTest>()) as *mut WasmCapiTestStartupErrorsTest;
        WasmCapiTestStartupErrorsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestTableTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_table_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_table_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_table_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestTableTest>()) as *mut WasmCapiTestTableTest;
        WasmCapiTestTableTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestThreadsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_threads_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_THREADS_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_threads_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_threads_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestThreadsTest>()) as *mut WasmCapiTestThreadsTest;
        WasmCapiTestThreadsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImplVtable<WasmCapiTestTrapsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_traps_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TEST_FACTORY_IMPL_WASM_CAPI_TEST_TRAPS_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_traps_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_traps_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestTrapsTest>()) as *mut WasmCapiTestTrapsTest;
        WasmCapiTestTrapsTest::construct(p);
        p as *mut Test
    }
}

pub trait New_31: Sized {
    unsafe fn new() -> Self;
}

pub trait New_27: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplStringAppendString8EntryToMapTestAppendThreeEntriesTest =
    TestFactoryImplVtable<AppendString8EntryToMapTestAppendThreeEntriesTestVtable<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplStringConvertJSONToCBORTestRoundTripValidJson16Test =
    TestFactoryImplVtable<ConvertJSONToCBORTestRoundTripValidJson16Test<basic_string<i8>>>;

pub trait New_32: Sized {
    unsafe fn new() -> Self;
}

pub trait New_35: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplStringConvertJSONToCBORTestRoundTripValidJsonTest =
    TestFactoryImplVtable<ConvertJSONToCBORTestRoundTripValidJsonTest<basic_string<i8>>>;

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeGenerationalBarrierDeferredTracingTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeGenerationalBarrierDeferredTracingTest::new_large_minor_gc_test_for_type_generational_barrier_deferred_tracing_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeGenerationalBarrierDeferredTracingTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeGenerationalBarrierDeferredTracingTest::new_small_minor_gc_test_for_type_generational_barrier_deferred_tracing_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::new_large_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::new_small_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::new_large_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::new_small_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeMinorCollectionTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeMinorCollectionTest::new_large_minor_gc_test_for_type_minor_collection_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeMinorCollectionTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeMinorCollectionTest::new_small_minor_gc_test_for_type_minor_collection_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeOldObjectIsNotVisitedTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeOldObjectIsNotVisitedTest::new_large_minor_gc_test_for_type_old_object_is_not_visited_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeOldObjectIsNotVisitedTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeOldObjectIsNotVisitedTest::new_small_minor_gc_test_for_type_old_object_is_not_visited_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::new_large_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::new_small_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::new_large_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::new_small_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::new_large_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::new_small_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_test()
    }
}

#[cfg(feature = "unittests")]
impl New_13 for TestFactoryImplLargeMinorGCTestForTypeStickyBitsTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplLargeMinorGCTestForTypeStickyBitsTest::new_large_minor_gc_test_for_type_sticky_bits_test()
    }
}

#[cfg(feature = "unittests")]
impl New_16 for TestFactoryImplSmallMinorGCTestForTypeStickyBitsTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplSmallMinorGCTestForTypeStickyBitsTest::new_small_minor_gc_test_for_type_sticky_bits_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<f64>>::new_f64_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<f32>>::new_f32_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>>::new_i32_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<i64>>::new_i64_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>>::new_isize_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>>::new_i16_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>>::new_i8_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>>::new_u8_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>>::new_u32_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<u64>>::new_u64_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>>::new_usize_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>>::new_u16_hashing_test_bit_equal_to_implies_same_bit_hash_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestBitEqualToTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<f64>>::new_f64_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestBitEqualToTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<f32>>::new_f32_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestBitEqualToTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<i32>>::new_i32_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestBitEqualToTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<i64>>::new_i64_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestBitEqualToTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<isize>>::new_isize_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestBitEqualToTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<i16>>::new_i16_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestBitEqualToTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<i8>>::new_i8_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestBitEqualToTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<u8>>::new_u8_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestBitEqualToTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<u32>>::new_u32_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestBitEqualToTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<u64>>::new_u64_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestBitEqualToTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<usize>>::new_usize_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestBitEqualToTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestBitEqualToTest<u16>>::new_u16_hashing_test_bit_equal_to_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<f64>>::new_f64_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<f32>>::new_f32_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<i32>>::new_i32_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<i64>>::new_i64_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<isize>>::new_isize_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<i16>>::new_i16_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<i8>>::new_i8_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<u8>>::new_u8_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<u32>>::new_u32_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<u64>>::new_u64_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<usize>>::new_usize_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestEqualToImpliesSameHashCodeTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestEqualToImpliesSameHashCodeTest<u16>>::new_u16_hashing_test_equal_to_implies_same_hash_code_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<f64>>::new_f64_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<f32>>::new_f32_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<i32>>::new_i32_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<i64>>::new_i64_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<isize>>::new_isize_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<i16>>::new_i16_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<i8>>::new_i8_hashing_test_hash_equals_hash_value_test(
        )
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<u8>>::new_u8_hashing_test_hash_equals_hash_value_test(
        )
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<u32>>::new_u32_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<u64>>::new_u64_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<usize>>::new_usize_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestHashEqualsHashValueTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashEqualsHashValueTest<u16>>::new_u16_hashing_test_hash_equals_hash_value_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestHashIsOkishTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<f64>>::new_f64_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestHashIsOkishTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<f32>>::new_f32_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestHashIsOkishTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<i32>>::new_i32_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestHashIsOkishTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<i64>>::new_i64_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestHashIsOkishTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<isize>>::new_isize_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestHashIsOkishTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<i16>>::new_i16_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestHashIsOkishTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<i8>>::new_i8_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestHashIsOkishTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<u8>>::new_u8_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestHashIsOkishTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<u32>>::new_u32_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestHashIsOkishTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<u64>>::new_u64_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestHashIsOkishTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<usize>>::new_usize_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestHashIsOkishTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsOkishTest<u16>>::new_u16_hashing_test_hash_is_okish_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<f64>>::new_f64_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<f32>>::new_f32_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<i32>>::new_i32_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<i64>>::new_i64_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<isize>>::new_isize_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<i16>>::new_i16_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<i8>>::new_i8_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<u8>>::new_u8_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<u32>>::new_u32_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<u64>>::new_u64_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestHashIsStatelessTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<usize>>::new_usize_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestHashIsStatelessTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashIsStatelessTest<u16>>::new_u16_hashing_test_hash_is_stateless_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<f64>>::new_f64_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<f32>>::new_f32_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<i32>>::new_i32_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<i64>>::new_i64_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<isize>>::new_isize_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<i16>>::new_i16_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<i8>>::new_i8_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<u8>>::new_u8_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<u32>>::new_u32_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<u64>>::new_u64_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<usize>>::new_usize_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestHashSpanUsesHashRangeTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashSpanUsesHashRangeTest<u16>>::new_u16_hashing_test_hash_span_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_6 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<f64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<f64>>::new_f64_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_8 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<f32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<f32>>::new_f32_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_4 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<i32>>::new_i32_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_17 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<i64>>::new_i64_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_2 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<isize>>::new_isize_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_7 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<i16>>::new_i16_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_11 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<i8>>::new_i8_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_9 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<u8>>::new_u8_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_3 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<u32>>::new_u32_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_14 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<u64>>::new_u64_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<usize>>::new_usize_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_5 for TestFactoryImplVtable<HashingTestHashValueArrayUsesHashRangeTest<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<HashingTestHashValueArrayUsesHashRangeTest<u16>>::new_u16_hashing_test_hash_value_array_uses_hash_range_test()
    }
}

#[cfg(feature = "unittests")]
impl New_33 for TestFactoryImplFloat32TypeFloatTyperTestDivideTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplFloat32TypeFloatTyperTestDivideTest::new_float32_type_float_typer_test_divide_test()
    }
}

#[cfg(feature = "unittests")]
impl New_28 for TestFactoryImplFloat64TypeFloatTyperTestDivideTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplFloat64TypeFloatTyperTestDivideTest::new_float64_type_float_typer_test_divide_test()
    }
}

#[cfg(feature = "unittests")]
impl New_33 for TestFactoryImplFloat32TypeFloatTyperTestSetWithSpecialsAndOverflowTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplFloat32TypeFloatTyperTestSetWithSpecialsAndOverflowTest::new_float32_type_float_typer_test_set_with_specials_and_overflow_test()
    }
}

#[cfg(feature = "unittests")]
impl New_28 for TestFactoryImplFloat64TypeFloatTyperTestSetWithSpecialsAndOverflowTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplFloat64TypeFloatTyperTestSetWithSpecialsAndOverflowTest::new_float64_type_float_typer_test_set_with_specials_and_overflow_test()
    }
}

#[cfg(feature = "unittests")]
impl New_34 for TestFactoryImplWord32TypeWordTyperTestAddTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplWord32TypeWordTyperTestAddTest::new_word32_type_word_typer_test_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_29 for TestFactoryImplWord64TypeWordTyperTestAddTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplWord64TypeWordTyperTestAddTest::new_word64_type_word_typer_test_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_34 for TestFactoryImplWord32TypeWordTyperTestWidenExponentialTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplWord32TypeWordTyperTestWidenExponentialTest::new_word32_type_word_typer_test_widen_exponential_test()
    }
}

#[cfg(feature = "unittests")]
impl New_29 for TestFactoryImplWord64TypeWordTyperTestWidenExponentialTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplWord64TypeWordTyperTestWidenExponentialTest::new_word64_type_word_typer_test_widen_exponential_test()
    }
}

#[cfg(feature = "unittests")]
impl New_23 for TestFactoryImplVtable<SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>>::new_group_portable_impl_swiss_table_group_test_empty_group_test()
    }
}

#[cfg(feature = "unittests")]
impl New_30 for TestFactoryImplVtable<SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>>::new_group_sse2_impl_swiss_table_group_test_empty_group_test()
    }
}

#[cfg(feature = "unittests")]
impl New_25 for TestFactoryImplVtable<SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>>::new_group_sse2_polyfill_swiss_table_group_test_empty_group_test()
    }
}

#[cfg(feature = "unittests")]
impl New_23 for TestFactoryImplVtable<SwissTableGroupTestMatchEmptyTestVtable<GroupPortableImpl>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestMatchEmptyTestVtable<GroupPortableImpl>>::new_group_portable_impl_swiss_table_group_test_match_empty_test()
    }
}

#[cfg(feature = "unittests")]
impl New_30 for TestFactoryImplVtable<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Impl>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Impl>>::new_group_sse2_impl_swiss_table_group_test_match_empty_test()
    }
}

#[cfg(feature = "unittests")]
impl New_25 for TestFactoryImplVtable<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Polyfill>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Polyfill>>::new_group_sse2_polyfill_swiss_table_group_test_match_empty_test()
    }
}

#[cfg(feature = "unittests")]
impl New_23 for TestFactoryImplVtable<SwissTableGroupTestMatchTest<GroupPortableImpl>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestMatchTest<GroupPortableImpl>>::new_group_portable_impl_swiss_table_group_test_match_test()
    }
}

#[cfg(feature = "unittests")]
impl New_30 for TestFactoryImplVtable<SwissTableGroupTestMatchTest<GroupSse2Impl>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestMatchTest<GroupSse2Impl>>::new_group_sse2_impl_swiss_table_group_test_match_test()
    }
}

#[cfg(feature = "unittests")]
impl New_25 for TestFactoryImplVtable<SwissTableGroupTestMatchTest<GroupSse2Polyfill>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SwissTableGroupTestMatchTest<GroupSse2Polyfill>>::new_group_sse2_polyfill_swiss_table_group_test_match_test()
    }
}

#[cfg(feature = "unittests")]
impl New_15 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<i32>>::new_i32_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_26 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<i64>>::new_i64_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_10 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<isize>>::new_isize_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_19 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<i16>>::new_i16_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_22 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<i8>>::new_i8_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_21 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<u8>>::new_u8_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_12 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<u32>>::new_u32_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_24 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<u64>>::new_u64_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_20 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<usize>>::new_usize_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_18 for TestFactoryImplVtable<UtilsTestSaturateAddTestVtable<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateAddTestVtable<u16>>::new_u16_utils_test_saturate_add_test()
    }
}

#[cfg(feature = "unittests")]
impl New_15 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<i32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<i32>>::new_i32_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_26 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<i64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<i64>>::new_i64_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_10 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<isize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<isize>>::new_isize_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_19 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<i16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<i16>>::new_i16_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_22 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<i8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<i8>>::new_i8_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_21 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<u8>>::new_u8_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_12 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<u32>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<u32>>::new_u32_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_24 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<u64>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<u64>>::new_u64_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_20 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<usize>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<usize>>::new_usize_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_18 for TestFactoryImplVtable<UtilsTestSaturateSubTestVtable<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<UtilsTestSaturateSubTestVtable<u16>>::new_u16_utils_test_saturate_sub_test()
    }
}

#[cfg(feature = "unittests")]
impl New_31 for TestFactoryImplVtable<SpanTestEmptyTestVtable<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self { TestFactoryImplVtable::<SpanTestEmptyTestVtable<u8>>::new_u8_span_test_empty_test() }
}

#[cfg(feature = "unittests")]
impl New_27 for TestFactoryImplVtable<SpanTestEmptyTestVtable<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self { TestFactoryImplVtable::<SpanTestEmptyTestVtable<u16>>::new_u16_span_test_empty_test() }
}

#[cfg(feature = "unittests")]
impl New_31 for TestFactoryImplVtable<SpanTestFiveItemsTestVtable<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SpanTestFiveItemsTestVtable<u8>>::new_u8_span_test_five_items_test()
    }
}

#[cfg(feature = "unittests")]
impl New_27 for TestFactoryImplVtable<SpanTestFiveItemsTestVtable<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SpanTestFiveItemsTestVtable<u16>>::new_u16_span_test_five_items_test()
    }
}

#[cfg(feature = "unittests")]
impl New_31 for TestFactoryImplVtable<SpanTestSingleItemTestVtable<u8>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SpanTestSingleItemTestVtable<u8>>::new_u8_span_test_single_item_test()
    }
}

#[cfg(feature = "unittests")]
impl New_27 for TestFactoryImplVtable<SpanTestSingleItemTestVtable<u16>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<SpanTestSingleItemTestVtable<u16>>::new_u16_span_test_single_item_test()
    }
}

#[cfg(feature = "unittests")]
impl New_32 for TestFactoryImplStringConvertJSONToCBORTestRoundTripValidJson16Test {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplStringConvertJSONToCBORTestRoundTripValidJson16Test::new_string_convert_json_to_cbor_test_round_trip_valid_json16_test()
    }
}

#[cfg(feature = "unittests")]
impl New_35 for TestFactoryImplVtable<ConvertJSONToCBORTestRoundTripValidJson16Test<VectorWasmType>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<ConvertJSONToCBORTestRoundTripValidJson16Test<VectorWasmType>>::new_u8_vector_convert_json_to_cbor_test_round_trip_valid_json16_test()
    }
}

#[cfg(feature = "unittests")]
impl New_32 for TestFactoryImplStringConvertJSONToCBORTestRoundTripValidJsonTest {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplStringConvertJSONToCBORTestRoundTripValidJsonTest::new_string_convert_json_to_cbor_test_round_trip_valid_json_test()
    }
}

#[cfg(feature = "unittests")]
impl New_35 for TestFactoryImplVtable<ConvertJSONToCBORTestRoundTripValidJsonTest<VectorWasmType>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        TestFactoryImplVtable::<ConvertJSONToCBORTestRoundTripValidJsonTest<VectorWasmType>>::new_u8_vector_convert_json_to_cbor_test_round_trip_valid_json_test()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImplVtable_2<TestClass> {
    pub destroy: unsafe fn(*mut TestFactoryImplVtable<TestClass>),
    pub delete: unsafe fn(*mut TestFactoryImplVtable<TestClass>),
    pub create_test: unsafe fn(*mut TestFactoryImplVtable<TestClass>) -> *mut Test,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeGenerationalBarrierDeferredTracingTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeGenerationalBarrierDeferredTracingTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest =
    TestFactoryImplVtable_2<
        MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<131072>>,
    >;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest =
    TestFactoryImplVtable_2<
        MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<64>>,
    >;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest =
    TestFactoryImplVtable_2<
        MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<131072>>,
    >;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeMinorCollectionTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeMinorCollectionTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeOldObjectIsNotVisitedTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeOldObjectIsNotVisitedTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest =
    TestFactoryImplVtable_2<
        MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<131072>>,
    >;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableLargeMinorGCTestForTypeStickyBitsTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableSmallMinorGCTestForTypeStickyBitsTest =
    TestFactoryImplVtable_2<MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<64>>>;

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<ActiveSystemPagesTestAddFullBitsetTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<ActiveSystemPagesTestAddFullBitsetTest> { destroy: TestFactoryImplVtable::<ActiveSystemPagesTestAddFullBitsetTest>::destroy_active_system_pages_test_add_full_bitset_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<ActiveSystemPagesTestAddFullBitsetTest>::destroy_active_system_pages_test_add_full_bitset_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<ActiveSystemPagesTestAddFullBitsetTest>::create_test_active_system_pages_test_add_full_bitset_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<ActiveSystemPagesTestAddUnalignedRangeTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<ActiveSystemPagesTestAddUnalignedRangeTest> { destroy: TestFactoryImplVtable::<ActiveSystemPagesTestAddUnalignedRangeTest>::destroy_active_system_pages_test_add_unaligned_range_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<ActiveSystemPagesTestAddUnalignedRangeTest>::destroy_active_system_pages_test_add_unaligned_range_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<ActiveSystemPagesTestAddUnalignedRangeTest>::create_test_active_system_pages_test_add_unaligned_range_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<ActiveSystemPagesTestAddTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<ActiveSystemPagesTestAddTest> {
        destroy: TestFactoryImplVtable::<ActiveSystemPagesTestAddTest>::destroy_active_system_pages_test_add_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<ActiveSystemPagesTestAddTest>::destroy_active_system_pages_test_add_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<ActiveSystemPagesTestAddTest>::create_test_active_system_pages_test_add_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<ActiveSystemPagesTestClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<ActiveSystemPagesTestClearTest> {
        destroy: TestFactoryImplVtable::<ActiveSystemPagesTestClearTest>::destroy_active_system_pages_test_clear_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<ActiveSystemPagesTestClearTest>::destroy_active_system_pages_test_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<ActiveSystemPagesTestClearTest>::create_test_active_system_pages_test_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<ActiveSystemPagesTestReduceFullBitsetTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<ActiveSystemPagesTestReduceFullBitsetTest> { destroy: TestFactoryImplVtable::<ActiveSystemPagesTestReduceFullBitsetTest>::destroy_active_system_pages_test_reduce_full_bitset_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<ActiveSystemPagesTestReduceFullBitsetTest>::destroy_active_system_pages_test_reduce_full_bitset_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<ActiveSystemPagesTestReduceFullBitsetTest>::create_test_active_system_pages_test_reduce_full_bitset_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<ActiveSystemPagesTestReduceTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<ActiveSystemPagesTestReduceTest> {
        destroy: TestFactoryImplVtable::<ActiveSystemPagesTestReduceTest>::destroy_active_system_pages_test_reduce_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<ActiveSystemPagesTestReduceTest>::destroy_active_system_pages_test_reduce_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<ActiveSystemPagesTestReduceTest>::create_test_active_system_pages_test_reduce_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BasicSlotSetInsertAndLookup1Test>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BasicSlotSetInsertAndLookup1Test> { destroy: TestFactoryImplVtable::<BasicSlotSetInsertAndLookup1Test>::destroy_basic_slot_set_insert_and_lookup1_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BasicSlotSetInsertAndLookup1Test>::destroy_basic_slot_set_insert_and_lookup1_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BasicSlotSetInsertAndLookup1Test>::create_test_basic_slot_set_insert_and_lookup1_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BasicSlotSetInsertAndLookup2Test>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BasicSlotSetInsertAndLookup2Test> { destroy: TestFactoryImplVtable::<BasicSlotSetInsertAndLookup2Test>::destroy_basic_slot_set_insert_and_lookup2_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BasicSlotSetInsertAndLookup2Test>::destroy_basic_slot_set_insert_and_lookup2_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BasicSlotSetInsertAndLookup2Test>::create_test_basic_slot_set_insert_and_lookup2_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BasicSlotSetIterateFromHalfwayTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BasicSlotSetIterateFromHalfwayTest> { destroy: TestFactoryImplVtable::<BasicSlotSetIterateFromHalfwayTest>::destroy_basic_slot_set_iterate_from_halfway_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BasicSlotSetIterateFromHalfwayTest>::destroy_basic_slot_set_iterate_from_halfway_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BasicSlotSetIterateFromHalfwayTest>::create_test_basic_slot_set_iterate_from_halfway_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<BasicSlotSetIterateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<BasicSlotSetIterateTest> {
        destroy: TestFactoryImplVtable::<BasicSlotSetIterateTest>::destroy_basic_slot_set_iterate_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<BasicSlotSetIterateTest>::destroy_basic_slot_set_iterate_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<BasicSlotSetIterateTest>::create_test_basic_slot_set_iterate_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<BasicSlotSetRemoveRangeTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<BasicSlotSetRemoveRangeTest> {
        destroy: TestFactoryImplVtable::<BasicSlotSetRemoveRangeTest>::destroy_basic_slot_set_remove_range_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<BasicSlotSetRemoveRangeTest>::destroy_basic_slot_set_remove_range_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<BasicSlotSetRemoveRangeTest>::create_test_basic_slot_set_remove_range_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<BasicSlotSetRemoveTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<BasicSlotSetRemoveTest> {
        destroy: TestFactoryImplVtable::<BasicSlotSetRemoveTest>::destroy_basic_slot_set_remove_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<BasicSlotSetRemoveTest>::destroy_basic_slot_set_remove_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<BasicSlotSetRemoveTest>::create_test_basic_slot_set_remove_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<BytesAndDurationTestClearTest> {
        destroy: TestFactoryImplVtable::<BytesAndDurationTestClearTest>::destroy_bytes_and_duration_test_clear_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<BytesAndDurationTestClearTest>::destroy_bytes_and_duration_test_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<BytesAndDurationTestClearTest>::create_test_bytes_and_duration_test_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestEmptyTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<BytesAndDurationTestEmptyTest> {
        destroy: TestFactoryImplVtable::<BytesAndDurationTestEmptyTest>::destroy_bytes_and_duration_test_empty_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<BytesAndDurationTestEmptyTest>::destroy_bytes_and_duration_test_empty_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<BytesAndDurationTestEmptyTest>::create_test_bytes_and_duration_test_empty_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestInitialAsAverageTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BytesAndDurationTestInitialAsAverageTest> { destroy: TestFactoryImplVtable::<BytesAndDurationTestInitialAsAverageTest>::destroy_bytes_and_duration_test_initial_as_average_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BytesAndDurationTestInitialAsAverageTest>::destroy_bytes_and_duration_test_initial_as_average_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BytesAndDurationTestInitialAsAverageTest>::create_test_bytes_and_duration_test_initial_as_average_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestMakeBytesAndDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BytesAndDurationTestMakeBytesAndDurationTest> { destroy: TestFactoryImplVtable::<BytesAndDurationTestMakeBytesAndDurationTest>::destroy_bytes_and_duration_test_make_bytes_and_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BytesAndDurationTestMakeBytesAndDurationTest>::destroy_bytes_and_duration_test_make_bytes_and_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BytesAndDurationTestMakeBytesAndDurationTest>::create_test_bytes_and_duration_test_make_bytes_and_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestMaxSpeedTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BytesAndDurationTestMaxSpeedTest> { destroy: TestFactoryImplVtable::<BytesAndDurationTestMaxSpeedTest>::destroy_bytes_and_duration_test_max_speed_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BytesAndDurationTestMaxSpeedTest>::destroy_bytes_and_duration_test_max_speed_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BytesAndDurationTestMaxSpeedTest>::create_test_bytes_and_duration_test_max_speed_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestMinSpeedTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BytesAndDurationTestMinSpeedTest> { destroy: TestFactoryImplVtable::<BytesAndDurationTestMinSpeedTest>::destroy_bytes_and_duration_test_min_speed_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BytesAndDurationTestMinSpeedTest>::destroy_bytes_and_duration_test_min_speed_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BytesAndDurationTestMinSpeedTest>::create_test_bytes_and_duration_test_min_speed_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestRingBufferAverageTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BytesAndDurationTestRingBufferAverageTest> { destroy: TestFactoryImplVtable::<BytesAndDurationTestRingBufferAverageTest>::destroy_bytes_and_duration_test_ring_buffer_average_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BytesAndDurationTestRingBufferAverageTest>::destroy_bytes_and_duration_test_ring_buffer_average_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BytesAndDurationTestRingBufferAverageTest>::create_test_bytes_and_duration_test_ring_buffer_average_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<BytesAndDurationTestSelectedDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<BytesAndDurationTestSelectedDurationTest> { destroy: TestFactoryImplVtable::<BytesAndDurationTestSelectedDurationTest>::destroy_bytes_and_duration_test_selected_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<BytesAndDurationTestSelectedDurationTest>::destroy_bytes_and_duration_test_selected_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<BytesAndDurationTestSelectedDurationTest>::create_test_bytes_and_duration_test_selected_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::create_test_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::create_test_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::destroy_incremental_marking_schedule_test_behind_schedule_returns_delta_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::destroy_incremental_marking_schedule_test_behind_schedule_returns_delta_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::create_test_incremental_marking_schedule_test_behind_schedule_returns_delta_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestEmptyStepDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestEmptyStepDurationTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::destroy_incremental_marking_schedule_test_empty_step_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::destroy_incremental_marking_schedule_test_empty_step_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::create_test_incremental_marking_schedule_test_empty_step_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::destroy_incremental_marking_schedule_test_first_step_returns_default_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::destroy_incremental_marking_schedule_test_first_step_returns_default_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::create_test_incremental_marking_schedule_test_first_step_returns_default_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::destroy_incremental_marking_schedule_test_get_current_step_info_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::destroy_incremental_marking_schedule_test_get_current_step_info_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::create_test_incremental_marking_schedule_test_get_current_step_info_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::create_test_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest> { destroy: TestFactoryImplVtable::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::destroy_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::destroy_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::create_test_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<SmoothedBytesAndDurationUpdateTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<SmoothedBytesAndDurationUpdateTest> { destroy: TestFactoryImplVtable::<SmoothedBytesAndDurationUpdateTest>::destroy_smoothed_bytes_and_duration_update_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<SmoothedBytesAndDurationUpdateTest>::destroy_smoothed_bytes_and_duration_update_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<SmoothedBytesAndDurationUpdateTest>::create_test_smoothed_bytes_and_duration_update_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<SmoothedBytesAndDurationZeroDeltaTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<SmoothedBytesAndDurationZeroDeltaTest> { destroy: TestFactoryImplVtable::<SmoothedBytesAndDurationZeroDeltaTest>::destroy_smoothed_bytes_and_duration_zero_delta_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<SmoothedBytesAndDurationZeroDeltaTest>::destroy_smoothed_bytes_and_duration_zero_delta_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<SmoothedBytesAndDurationZeroDeltaTest>::create_test_smoothed_bytes_and_duration_zero_delta_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestClearTest> {
        destroy: TestFactoryImplVtable::<WorkListTestClearTest>::destroy_work_list_test_clear_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestClearTest>::destroy_work_list_test_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WorkListTestClearTest>::create_test_work_list_test_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestCreateEmptyTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestCreateEmptyTest> {
        destroy: TestFactoryImplVtable::<WorkListTestCreateEmptyTest>::destroy_work_list_test_create_empty_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestCreateEmptyTest>::destroy_work_list_test_create_empty_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WorkListTestCreateEmptyTest>::create_test_work_list_test_create_empty_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestFlushToGlobalPopSegmentTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestFlushToGlobalPopSegmentTest> { destroy: TestFactoryImplVtable::<WorkListTestFlushToGlobalPopSegmentTest>::destroy_work_list_test_flush_to_global_pop_segment_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestFlushToGlobalPopSegmentTest>::destroy_work_list_test_flush_to_global_pop_segment_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestFlushToGlobalPopSegmentTest>::create_test_work_list_test_flush_to_global_pop_segment_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestFlushToGlobalPushSegmentTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestFlushToGlobalPushSegmentTest> { destroy: TestFactoryImplVtable::<WorkListTestFlushToGlobalPushSegmentTest>::destroy_work_list_test_flush_to_global_push_segment_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestFlushToGlobalPushSegmentTest>::destroy_work_list_test_flush_to_global_push_segment_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestFlushToGlobalPushSegmentTest>::create_test_work_list_test_flush_to_global_push_segment_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestGlobalUpdateNullTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestGlobalUpdateNullTest> { destroy: TestFactoryImplVtable::<WorkListTestGlobalUpdateNullTest>::destroy_work_list_test_global_update_null_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestGlobalUpdateNullTest>::destroy_work_list_test_global_update_null_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestGlobalUpdateNullTest>::create_test_work_list_test_global_update_null_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestGlobalUpdateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestGlobalUpdateTest> {
        destroy: TestFactoryImplVtable::<WorkListTestGlobalUpdateTest>::destroy_work_list_test_global_update_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestGlobalUpdateTest>::destroy_work_list_test_global_update_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestGlobalUpdateTest>::create_test_work_list_test_global_update_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestLocalClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestLocalClearTest> {
        destroy: TestFactoryImplVtable::<WorkListTestLocalClearTest>::destroy_work_list_test_local_clear_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestLocalClearTest>::destroy_work_list_test_local_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WorkListTestLocalClearTest>::create_test_work_list_test_local_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestLocalPushPopTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestLocalPushPopTest> {
        destroy: TestFactoryImplVtable::<WorkListTestLocalPushPopTest>::destroy_work_list_test_local_push_pop_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestLocalPushPopTest>::destroy_work_list_test_local_push_pop_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestLocalPushPopTest>::create_test_work_list_test_local_push_pop_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestLocalPushStaysPrivateTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestLocalPushStaysPrivateTest> { destroy: TestFactoryImplVtable::<WorkListTestLocalPushStaysPrivateTest>::destroy_work_list_test_local_push_stays_private_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestLocalPushStaysPrivateTest>::destroy_work_list_test_local_push_stays_private_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestLocalPushStaysPrivateTest>::create_test_work_list_test_local_push_stays_private_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestMergeGlobalPoolTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestMergeGlobalPoolTest> {
        destroy:
            TestFactoryImplVtable::<WorkListTestMergeGlobalPoolTest>::destroy_work_list_test_merge_global_pool_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestMergeGlobalPoolTest>::destroy_work_list_test_merge_global_pool_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestMergeGlobalPoolTest>::create_test_work_list_test_merge_global_pool_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestMultipleSegmentsStolenTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestMultipleSegmentsStolenTest> { destroy: TestFactoryImplVtable::<WorkListTestMultipleSegmentsStolenTest>::destroy_work_list_test_multiple_segments_stolen_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestMultipleSegmentsStolenTest>::destroy_work_list_test_multiple_segments_stolen_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestMultipleSegmentsStolenTest>::create_test_work_list_test_multiple_segments_stolen_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentClearTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentClearTest>::destroy_work_list_test_segment_clear_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentClearTest>::destroy_work_list_test_segment_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestSegmentClearTest>::create_test_work_list_test_segment_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentCreateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentCreateTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentCreateTest>::destroy_work_list_test_segment_create_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentCreateTest>::destroy_work_list_test_segment_create_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestSegmentCreateTest>::create_test_work_list_test_segment_create_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentIsEmptyTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentIsEmptyTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentIsEmptyTest>::destroy_work_list_test_segment_is_empty_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentIsEmptyTest>::destroy_work_list_test_segment_is_empty_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestSegmentIsEmptyTest>::create_test_work_list_test_segment_is_empty_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentIsFullTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentIsFullTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentIsFullTest>::destroy_work_list_test_segment_is_full_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentIsFullTest>::destroy_work_list_test_segment_is_full_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestSegmentIsFullTest>::create_test_work_list_test_segment_is_full_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentPushPopTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentPushPopTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentPushPopTest>::destroy_work_list_test_segment_push_pop_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentPushPopTest>::destroy_work_list_test_segment_push_pop_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestSegmentPushPopTest>::create_test_work_list_test_segment_push_pop_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentPushTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentPushTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentPushTest>::destroy_work_list_test_segment_push_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentPushTest>::destroy_work_list_test_segment_push_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WorkListTestSegmentPushTest>::create_test_work_list_test_segment_push_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentUpdateFalseTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestSegmentUpdateFalseTest> { destroy: TestFactoryImplVtable::<WorkListTestSegmentUpdateFalseTest>::destroy_work_list_test_segment_update_false_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestSegmentUpdateFalseTest>::destroy_work_list_test_segment_update_false_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestSegmentUpdateFalseTest>::create_test_work_list_test_segment_update_false_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WorkListTestSegmentUpdateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WorkListTestSegmentUpdateTest> {
        destroy: TestFactoryImplVtable::<WorkListTestSegmentUpdateTest>::destroy_work_list_test_segment_update_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WorkListTestSegmentUpdateTest>::destroy_work_list_test_segment_update_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WorkListTestSegmentUpdateTest>::create_test_work_list_test_segment_update_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WorkListTestSingleSegmentStealTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WorkListTestSingleSegmentStealTest> { destroy: TestFactoryImplVtable::<WorkListTestSingleSegmentStealTest>::destroy_work_list_test_single_segment_steal_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WorkListTestSingleSegmentStealTest>::destroy_work_list_test_single_segment_steal_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WorkListTestSingleSegmentStealTest>::create_test_work_list_test_single_segment_steal_test, _of: std::marker::PhantomData } },
));

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableFloat32TypeFloatTyperTestDivideTest =
    TestFactoryImplVtable_2<FloatTyperTestDivideTestVtable<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableFloat64TypeFloatTyperTestDivideTest =
    TestFactoryImplVtable_2<FloatTyperTestDivideTestVtable<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableFloat32TypeFloatTyperTestSetWithSpecialsAndOverflowTest =
    TestFactoryImplVtable_2<FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableFloat64TypeFloatTyperTestSetWithSpecialsAndOverflowTest =
    TestFactoryImplVtable_2<FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableWord32TypeWordTyperTestAddTest =
    TestFactoryImplVtable_2<WordTyperTestAddTestVtable<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableWord64TypeWordTyperTestAddTest =
    TestFactoryImplVtable_2<WordTyperTestAddTestVtable<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableWord32TypeWordTyperTestWidenExponentialTest =
    TestFactoryImplVtable_2<WordTyperTestWidenExponentialTestVtable<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableWord64TypeWordTyperTestWidenExponentialTest =
    TestFactoryImplVtable_2<WordTyperTestWidenExponentialTestVtable<WordType<64>>>;

pub static TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiCallbacksTestGCTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiCallbacksTestGCTest> {
        destroy: TestFactoryImplVtable::<WasmCapiCallbacksTestGCTest>::destroy_wasm_capi_callbacks_test_gc_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiCallbacksTestGCTest>::destroy_wasm_capi_callbacks_test_gc_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiCallbacksTestGCTest>::create_test_wasm_capi_callbacks_test_gc_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiCallbacksTestTrapTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiCallbacksTestTrapTest> {
        destroy: TestFactoryImplVtable::<WasmCapiCallbacksTestTrapTest>::destroy_wasm_capi_callbacks_test_trap_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiCallbacksTestTrapTest>::destroy_wasm_capi_callbacks_test_trap_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WasmCapiCallbacksTestTrapTest>::create_test_wasm_capi_callbacks_test_trap_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WasmCapiTestCapiFunctionLifetimesTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WasmCapiTestCapiFunctionLifetimesTest> { destroy: TestFactoryImplVtable::<WasmCapiTestCapiFunctionLifetimesTest>::destroy_wasm_capi_test_capi_function_lifetimes_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WasmCapiTestCapiFunctionLifetimesTest>::destroy_wasm_capi_test_capi_function_lifetimes_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WasmCapiTestCapiFunctionLifetimesTest>::create_test_wasm_capi_test_capi_function_lifetimes_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest> { destroy: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::destroy_wasm_capi_test_direct_call_capi_function_with_many_args_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::destroy_wasm_capi_test_direct_call_capi_function_with_many_args_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::create_test_wasm_capi_test_direct_call_capi_function_with_many_args_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WasmCapiTestDirectCallCapiFunctionTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WasmCapiTestDirectCallCapiFunctionTest> { destroy: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionTest>::destroy_wasm_capi_test_direct_call_capi_function_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionTest>::destroy_wasm_capi_test_direct_call_capi_function_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionTest>::create_test_wasm_capi_test_direct_call_capi_function_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WasmCapiTestFuncRefCallbackAndReturnTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WasmCapiTestFuncRefCallbackAndReturnTest> { destroy: TestFactoryImplVtable::<WasmCapiTestFuncRefCallbackAndReturnTest>::destroy_wasm_capi_test_func_ref_callback_and_return_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WasmCapiTestFuncRefCallbackAndReturnTest>::destroy_wasm_capi_test_func_ref_callback_and_return_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WasmCapiTestFuncRefCallbackAndReturnTest>::create_test_wasm_capi_test_func_ref_callback_and_return_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_GLOBALS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestGlobalsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestGlobalsTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestGlobalsTest>::destroy_wasm_capi_test_globals_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestGlobalsTest>::destroy_wasm_capi_test_globals_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestGlobalsTest>::create_test_wasm_capi_test_globals_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_HOST_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestHostRefTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestHostRefTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestHostRefTest>::destroy_wasm_capi_test_host_ref_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestHostRefTest>::destroy_wasm_capi_test_host_ref_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestHostRefTest>::create_test_wasm_capi_test_host_ref_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WasmCapiTestInstanceFinalizationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WasmCapiTestInstanceFinalizationTest> { destroy: TestFactoryImplVtable::<WasmCapiTestInstanceFinalizationTest>::destroy_wasm_capi_test_instance_finalization_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WasmCapiTestInstanceFinalizationTest>::destroy_wasm_capi_test_instance_finalization_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WasmCapiTestInstanceFinalizationTest>::create_test_wasm_capi_test_instance_finalization_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestMemoryTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestMemoryTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestMemoryTest>::destroy_wasm_capi_test_memory_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestMemoryTest>::destroy_wasm_capi_test_memory_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestMemoryTest>::create_test_wasm_capi_test_memory_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestMultiReturnTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestMultiReturnTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestMultiReturnTest>::destroy_wasm_capi_test_multi_return_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestMultiReturnTest>::destroy_wasm_capi_test_multi_return_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestMultiReturnTest>::create_test_wasm_capi_test_multi_return_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable_2<WasmCapiTestMultiStoresOneThreadTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable_2::<WasmCapiTestMultiStoresOneThreadTest> { destroy: TestFactoryImplVtable::<WasmCapiTestMultiStoresOneThreadTest>::destroy_wasm_capi_test_multi_stores_one_thread_test, delete: |p0| unsafe {
        TestFactoryImplVtable::<WasmCapiTestMultiStoresOneThreadTest>::destroy_wasm_capi_test_multi_stores_one_thread_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImplVtable::<WasmCapiTestMultiStoresOneThreadTest>::create_test_wasm_capi_test_multi_stores_one_thread_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_RECURSION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestRecursionTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestRecursionTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestRecursionTest>::destroy_wasm_capi_test_recursion_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestRecursionTest>::destroy_wasm_capi_test_recursion_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestRecursionTest>::create_test_wasm_capi_test_recursion_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_REFLECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestReflectTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestReflectTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestReflectTest>::destroy_wasm_capi_test_reflect_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestReflectTest>::destroy_wasm_capi_test_reflect_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestReflectTest>::create_test_wasm_capi_test_reflect_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestRegressionsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestRegressionsTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestRegressionsTest>::destroy_wasm_capi_test_regressions_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestRegressionsTest>::destroy_wasm_capi_test_regressions_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestRegressionsTest>::create_test_wasm_capi_test_regressions_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestSerializeTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestSerializeTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestSerializeTest>::destroy_wasm_capi_test_serialize_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestSerializeTest>::destroy_wasm_capi_test_serialize_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestSerializeTest>::create_test_wasm_capi_test_serialize_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestStartupErrorsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestStartupErrorsTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestStartupErrorsTest>::destroy_wasm_capi_test_startup_errors_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestStartupErrorsTest>::destroy_wasm_capi_test_startup_errors_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImplVtable::<WasmCapiTestStartupErrorsTest>::create_test_wasm_capi_test_startup_errors_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestTableTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestTableTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestTableTest>::destroy_wasm_capi_test_table_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestTableTest>::destroy_wasm_capi_test_table_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestTableTest>::create_test_wasm_capi_test_table_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_THREADS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestThreadsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestThreadsTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestThreadsTest>::destroy_wasm_capi_test_threads_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestThreadsTest>::destroy_wasm_capi_test_threads_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestThreadsTest>::create_test_wasm_capi_test_threads_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_TRAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable_2<WasmCapiTestTrapsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable_2::<WasmCapiTestTrapsTest> {
        destroy: TestFactoryImplVtable::<WasmCapiTestTrapsTest>::destroy_wasm_capi_test_traps_test,
        delete: |p0| unsafe {
            TestFactoryImplVtable::<WasmCapiTestTrapsTest>::destroy_wasm_capi_test_traps_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImplVtable::<WasmCapiTestTrapsTest>::create_test_wasm_capi_test_traps_test,
        _of: std::marker::PhantomData,
    },
},));

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableStringAppendString8EntryToMapTestAppendThreeEntriesTest =
    TestFactoryImplVtable_2<AppendString8EntryToMapTestAppendThreeEntriesTestVtable<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableStringConvertJSONToCBORTestRoundTripValidJson16Test =
    TestFactoryImplVtable_2<ConvertJSONToCBORTestRoundTripValidJson16Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableStringConvertJSONToCBORTestRoundTripValidJsonTest =
    TestFactoryImplVtable_2<ConvertJSONToCBORTestRoundTripValidJsonTest<basic_string<i8>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLocation {
    pub file: basic_string<i8>,
    pub line: i32,
}

impl CodeLocation {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).file, &raw const (*p1).file);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).file, &raw mut (*p1).file);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).file); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, a_file: *mut basic_string<i8>, a_line: i32) {
        <basic_string<i8>>::construct_move(&raw mut (*this).file, a_file);
        (*this).line = a_line;
    }
}

impl rt::Destroy for CodeLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeLocation) { CodeLocation::destroy(this) }
}

#[inline]
pub unsafe fn get_not_default_or_null(a: Option<unsafe fn()>, def: Option<unsafe fn()>) -> Option<unsafe fn()> {
    if rt::fn_address(a) == rt::fn_address(def) { None } else { a }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver<T> {
    pub base: T,
}

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeGenerationalBarrierDeferredTracingTest =
    SuiteApiResolver<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeGenerationalBarrierDeferredTracingTest =
    SuiteApiResolver<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest = SuiteApiResolver<
    MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<131072>>,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest =
    SuiteApiResolver<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest =
    SuiteApiResolver<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest =
    SuiteApiResolver<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeMinorCollectionTest =
    SuiteApiResolver<MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeMinorCollectionTest =
    SuiteApiResolver<MinorGCTestForTypeMinorCollectionTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeOldObjectIsNotVisitedTest =
    SuiteApiResolver<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeOldObjectIsNotVisitedTest =
    SuiteApiResolver<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest =
    SuiteApiResolver<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest =
    SuiteApiResolver<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest =
    SuiteApiResolver<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest =
    SuiteApiResolver<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest =
    SuiteApiResolver<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest =
    SuiteApiResolver<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverLargeMinorGCTestForTypeStickyBitsTest =
    SuiteApiResolver<MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSmallMinorGCTestForTypeStickyBitsTest =
    SuiteApiResolver<MinorGCTestForTypeStickyBitsTestVtable<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverTestWithContext = SuiteApiResolver<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverTestShadowRealmWithContext = SuiteApiResolver<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSharedHeapTestStateWithHandleUnparked =
    SuiteApiResolver<SharedHeapTestBase<StateWithHandle, false>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSharedHeapTestStateWithHandleParked =
    SuiteApiResolver<SharedHeapTestBase<StateWithHandle, true>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked =
    SuiteApiResolver<SharedHeapTestBase<StateWithRawPointer, false>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSharedHeapTestStateWithRawPointerParked =
    SuiteApiResolver<SharedHeapTestBase<StateWithRawPointer, true>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverInnerPointerResolutionHeapTest = SuiteApiResolver<
    WithInnerPointerResolutionMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverTestWithIsolate = SuiteApiResolver<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverTestJSSharedMemoryWithIsolate = SuiteApiResolver<
    WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverSharedHeapEmptyTestPlatform = SuiteApiResolver<
    WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverUnifiedHeapTest = SuiteApiResolver<
    WithUnifiedHeapVtable<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverTestWithZone = SuiteApiResolver<WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverFloat32TypeFloatTyperTestDivideTest =
    SuiteApiResolver<FloatTyperTestDivideTestVtable<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverFloat64TypeFloatTyperTestDivideTest =
    SuiteApiResolver<FloatTyperTestDivideTestVtable<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverFloat32TypeFloatTyperTestSetWithSpecialsAndOverflowTest =
    SuiteApiResolver<FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverFloat64TypeFloatTyperTestSetWithSpecialsAndOverflowTest =
    SuiteApiResolver<FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverWord32TypeWordTyperTestAddTest = SuiteApiResolver<WordTyperTestAddTestVtable<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverWord64TypeWordTyperTestAddTest = SuiteApiResolver<WordTyperTestAddTestVtable<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverWord32TypeWordTyperTestWidenExponentialTest =
    SuiteApiResolver<WordTyperTestWidenExponentialTestVtable<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverWord64TypeWordTyperTestWidenExponentialTest =
    SuiteApiResolver<WordTyperTestWidenExponentialTestVtable<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverFunctionBodyDecoderTest =
    SuiteApiResolver<FunctionBodyDecoderTestBase<WithDefaultPlatformMixinVtable<Test>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverWasmUninitializedTestBase =
    SuiteApiResolver<WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverStringAppendString8EntryToMapTestAppendThreeEntriesTest =
    SuiteApiResolver<AppendString8EntryToMapTestAppendThreeEntriesTestVtable<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverStringConvertJSONToCBORTestRoundTripValidJson16Test =
    SuiteApiResolver<ConvertJSONToCBORTestRoundTripValidJson16Test<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverStringConvertJSONToCBORTestRoundTripValidJsonTest =
    SuiteApiResolver<ConvertJSONToCBORTestRoundTripValidJsonTest<basic_string<i8>>>;

impl<T: Copy> SuiteApiResolver<T> {
    #[inline]
    pub unsafe fn get_set_up_case_or_suite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::set_up_test_case), Some(Test::set_up_test_case));
        let test_suite_fp = get_not_default_or_null(Some(Test::set_up_test_suite), Some(Test::set_up_test_suite));
        if !is_true(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    512,
                );
                basic_ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both SetUpTestSuite and SetUpTestCase, please make sure there is only one present at ".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_set_up_case_or_suite_str(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::set_up_test_case), Some(Test::set_up_test_case));
        let test_suite_fp =
            get_not_default_or_null(Some(TestWithPlatform::set_up_test_suite), Some(Test::set_up_test_suite));
        if !is_true(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    512,
                );
                basic_ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both SetUpTestSuite and SetUpTestCase, please make sure there is only one present at ".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }

    #[inline]
    pub unsafe fn get_tear_down_case_or_suite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::tear_down_test_case), Some(Test::tear_down_test_case));
        let test_suite_fp = get_not_default_or_null(Some(Test::tear_down_test_suite), Some(Test::tear_down_test_suite));
        if !is_true(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    533,
                );
                basic_ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both TearDownTestSuite and TearDownTestCase, please make sure there is only one present at".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if !test_case_fp.is_none() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_tear_down_case_or_suite_str(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::tear_down_test_case), Some(Test::tear_down_test_case));
        let test_suite_fp =
            get_not_default_or_null(Some(TestWithPlatform::tear_down_test_suite), Some(Test::tear_down_test_suite));
        if !is_true(!test_case_fp.is_some() || !test_suite_fp.is_some()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    533,
                );
                basic_ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both TearDownTestSuite and TearDownTestCase, please make sure there is only one present at".as_ptr()), filename), c":".as_ptr()), line_num);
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
    pub registered: bool,
    pub registered_tests: *mut RegisteredTest,
}

/// Caller-owned POD node linked into registered_tests; must outlive this
/// TypedTestSuitePState instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisteredTest {
    pub name: *const i8,
    pub file: *const i8,
    pub line: i32,
    pub next: *mut RegisteredTest,
}

impl TypedTestSuitePState {
    #[inline]
    pub unsafe fn test_exists(self, test_name: *const basic_string<i8>) -> bool { !self.find_test(test_name).is_null() }

    #[inline]
    pub unsafe fn find_test(self, test_name: *const basic_string<i8>) -> *const RegisteredTest {
        let mut it = self.registered_tests as *const RegisteredTest;
        while !it.is_null() {
            if eq_str(test_name, (*it).name) {
                return it;
            }
            it = (*it).next;
        }
        std::ptr::null::<RegisteredTest>()
    }
}

/// Skips to the first non-space char after the first comma in 'str';
/// returns NULL if no comma is found in 'str'.
#[inline]
pub unsafe fn skip_comma(str_: *const i8) -> *const i8 {
    let mut comma = strchr_str(str_, b',' as i32);
    if comma.is_null() {
        return std::ptr::null::<i8>();
    }
    while is_space(*{
        comma = comma.add(1);
        comma
    }) {}
    comma
}

/// Returns the prefix of 'str' before the first comma in it; returns
/// the entire string if it contains no comma.
#[inline]
pub unsafe fn get_prefix_until_comma(ret: *mut basic_string<i8>, str_: *const i8) {
    let comma = strchr_str(str_, b',' as i32);
    if comma.is_null() {
        <basic_string<i8>>::construct_with_s(ret, str_, rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::construct_with_first_str(ret, str_, comma, rt::zeroed!(allocator<i8>));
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
    #[inline]
    pub unsafe fn get_name(ret: *mut basic_string<i8>, i: i32) { streamable_to_string::<i32>(ret, &raw const i); }
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types<T: Copy>(p1: Types_9<T>, result: *mut VectorStringAllocator, i: i32) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_2<T: Copy, U: Copy>(
    p1: Types<T, U>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types::<U>(rt::zeroed::<Types_9<U>>(), result, i.wrapping_add(1));
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    p1: Types_12<T, U, V, W, X, Y>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_12::<U, V, W, X, Y>(
        rt::zeroed::<Types_18<U, V, W, X, Y>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_3<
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
    p1: Types_5<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_13::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types_7<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_4<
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
    p1: Types_6<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_14::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types_8<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_5<T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: Types_13<T, U, V, W>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_15::<U, V, W>(rt::zeroed::<Types_10<U, V, W>>(), result, i.wrapping_add(1));
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_6<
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
    p1: Types_4<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_16::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
        rt::zeroed::<Types_11<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_7<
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
    p1: Types_14<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_9::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(
        rt::zeroed::<Types_16<U, V, W, X, Y, Z, T2, T2_2, T2_3>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_8<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    p1: Types_15<T, U, V, W, X, Y, Z, T2>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_11::<U, V, W, X, Y, Z, T2>(
        rt::zeroed::<Types_17<U, V, W, X, Y, Z, T2>>(),
        result,
        i.wrapping_add(1),
    );
}

pub unsafe fn generate_names_recursively<Types: Copy, T: Copy>(p1: Types, result: *mut VectorStringAllocator, i: i32)
where
    T: GenerateNamesRecursively,
{
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    <T as GenerateNamesRecursively>::generate_names_recursively(rt::zeroed::<T>(), result, i.wrapping_add(1));
}

pub trait GenerateNamesRecursively: Sized {
    unsafe fn generate_names_recursively(p1: Self, result: *mut VectorStringAllocator, i: i32);
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_9<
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
    p1: Types_16<T, U, V, W, X, Y, Z, T2, T2_2>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_8::<U, V, W, X, Y, Z, T2, T2_2>(
        rt::zeroed::<Types_15<U, V, W, X, Y, Z, T2, T2_2>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_10<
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
    p1: Types_3<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_3::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types_5<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_11<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    p1: Types_17<T, U, V, W, X, Y, Z>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_2::<U, V, W, X, Y, Z>(
        rt::zeroed::<Types_12<U, V, W, X, Y, Z>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_12<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    p1: Types_18<T, U, V, W, X>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_5::<U, V, W, X>(rt::zeroed::<Types_13<U, V, W, X>>(), result, i.wrapping_add(1));
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_13<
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
    p1: Types_7<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_4::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types_6<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_14<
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
    p1: Types_8<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_6::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types_4<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_15<T: Copy, U: Copy, V: Copy>(
    p1: Types_10<T, U, V>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_2::<U, V>(rt::zeroed::<Types<U, V>>(), result, i.wrapping_add(1));
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_16<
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
    p1: Types_11<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    result: *mut VectorStringAllocator,
    i: i32,
) {
    {
        rt::temp!(t, basic_string<i8>);
        DefaultNameGenerator::get_name(t.p(), i);
        VectorStringAllocator::push_back_move_string_basic_string(result, t.live());
    }
    generate_names_recursively_types_7::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
        rt::zeroed::<Types_14<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
impl<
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
> GenerateNamesRecursively for Types_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>
{
    #[inline(always)]
    unsafe fn generate_names_recursively(p1: Self, result: *mut VectorStringAllocator, i: i32) {
        generate_names_recursively::<
            Types_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
            Types_3<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>,
        >(p1, result, i)
    }
}

#[cfg(feature = "unittests")]
impl GenerateNamesRecursively for TypesU8I64F32 {
    #[inline(always)]
    unsafe fn generate_names_recursively(p1: Self, result: *mut VectorStringAllocator, i: i32) {
        generate_names_recursively::<TypesU8I64F32, TypesI16I64F32>(p1, result, i)
    }
}

#[cfg(feature = "unittests")]
impl GenerateNamesRecursively for TypesI16I64F32 {
    #[inline(always)]
    unsafe fn generate_names_recursively(p1: Self, result: *mut VectorStringAllocator, i: i32) {
        generate_names_recursively::<TypesI16I64F32, TypesU16I64F32>(p1, result, i)
    }
}

#[cfg(feature = "unittests")]
impl<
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
> GenerateNamesRecursively for Types_3<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>
{
    #[inline(always)]
    unsafe fn generate_names_recursively(p1: Self, result: *mut VectorStringAllocator, i: i32) {
        generate_names_recursively_types_10::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(p1, result, i)
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names<T: Copy, U: Copy>(ret: *mut VectorStringAllocator) {
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    generate_names_recursively_2::<T, U>(rt::zeroed::<Types<T, U>>(), ret, 0);
    core::mem::forget(_result);
}

pub unsafe fn generate_names_i8<Types: Copy, T: Copy>(ret: *mut VectorStringAllocator)
where
    T: GenerateNamesRecursively,
{
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    generate_names_recursively::<Types, T>(rt::zeroed::<Types>(), ret, 0);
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
pub struct TypeParameterizedTest<Types> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Types>,
}

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestLarge = TypeParameterizedTest<Types_9<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestF32 = TypeParameterizedTest<Types<f32, f64>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestFloat64Type = TypeParameterizedTest<Types_9<FloatType<64>>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestWord64Type = TypeParameterizedTest<Types_9<WordType<64>>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestGroupSse2Polyfill = TypeParameterizedTest<Types<GroupSse2Polyfill, GroupPortableImpl>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestIsize = TypeParameterizedTest<Types<isize, usize>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestU8 = TypeParameterizedTest<Types<u8, u16>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestString = TypeParameterizedTest<Types_9<basic_string<i8>>>;

#[cfg(feature = "unittests")]
impl TypeParameterizedTestLarge {
    /// 'index' is the index of the test in the type list 'Types'
    /// specified in INSTANTIATE_TYPED_TEST_SUITE_P(Prefix, TestSuite,
    /// Types).  Valid values for 'index' are [0, N - 1] where N is the
    /// length of Types.
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_13,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_large(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite_str(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite_str(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_13>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesLarge> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_16,
        TestFactoryImplVtable<U>: New_13,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_small(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite_str(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite_str(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_16>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestLarge::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types_9<f64>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_f64(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_f64(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_6>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTestF32 {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_8,
        TestFactoryImplVtable<U>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_f32(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_f32(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_8>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<Types_9<f64>>::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

impl<Types: Copy> TypeParameterizedTest<Types> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_2<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_4,
        TestFactoryImplVtable<V>: New_3,
        TestFactoryImplVtable<X>: New_2,
        TestFactoryImplVtable<Z>: New,
        TypeParameterizedTest<T2>: Register<T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_i32(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i32_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_4>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_6::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_3<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_2,
        TestFactoryImplVtable<V>: New,
        TypeParameterizedTest<W>: Register<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_isize(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_isize_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_2>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_7::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_4<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
        T2_16: Copy,
        T2_17: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_7,
        TestFactoryImplVtable<V>: New_5,
        TestFactoryImplVtable<X>: New_4,
        TestFactoryImplVtable<Z>: New_3,
        TestFactoryImplVtable<T2_2>: New_2,
        TestFactoryImplVtable<T2_4>: New,
        TypeParameterizedTest<T2_5>:
            Register<T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_i16(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i16_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_7>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_8::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
                T2_14,
                T2_15,
                T2_16,
                T2_17,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
        T2_16: Copy,
        T2_17: Copy,
        T2_18: Copy,
        T2_19: Copy,
        T2_20: Copy,
        T2_21: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_11,
        TestFactoryImplVtable<V>: New_9,
        TestFactoryImplVtable<X>: New_7,
        TestFactoryImplVtable<Z>: New_5,
        TestFactoryImplVtable<T2_2>: New_4,
        TestFactoryImplVtable<T2_4>: New_3,
        TestFactoryImplVtable<T2_6>: New_2,
        TestFactoryImplVtable<T2_8>: New,
        TypeParameterizedTest<T2_9>:
            Register<T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17, T2_18, T2_19, T2_20, T2_21>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    gtest_support::get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i8_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_11>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_5::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
                T2_14,
                T2_15,
                T2_16,
                T2_17,
                T2_18,
                T2_19,
                T2_20,
                T2_21,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_5<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
        T2_16: Copy,
        T2_17: Copy,
        T2_18: Copy,
        T2_19: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_9,
        TestFactoryImplVtable<V>: New_7,
        TestFactoryImplVtable<X>: New_5,
        TestFactoryImplVtable<Z>: New_4,
        TestFactoryImplVtable<T2_2>: New_3,
        TestFactoryImplVtable<T2_4>: New_2,
        TestFactoryImplVtable<T2_6>: New,
        TypeParameterizedTest<T2_7>:
            Register<T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17, T2_18, T2_19>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u8(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u8_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_9>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_4::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
                T2_14,
                T2_15,
                T2_16,
                T2_17,
                T2_18,
                T2_19,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_6<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_3,
        TestFactoryImplVtable<V>: New_2,
        TestFactoryImplVtable<X>: New,
        TypeParameterizedTest<Y>: Register<Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u32(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u32_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_3>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_3::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_7<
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
        T2_6: Copy,
        T2_7: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New,
        TypeParameterizedTest<U>: Register<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_usize(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_usize_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            <TypeParameterizedTest<U> as Register<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>>::register(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_8<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_5,
        TestFactoryImplVtable<V>: New_4,
        TestFactoryImplVtable<X>: New_3,
        TestFactoryImplVtable<Z>: New_2,
        TestFactoryImplVtable<T2_2>: New,
        TypeParameterizedTest<T2_3>:
            Register<T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u16(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u16_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_5>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_2::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
                T2_14,
                T2_15,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_9<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_15,
        TestFactoryImplVtable<V>: New_12,
        TestFactoryImplVtable<X>: New_10,
        TypeParameterizedTest<Y>: Register_2<Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_i32(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i32_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_15>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_14::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_10<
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
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_10,
        TypeParameterizedTest<U>: Register_2<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_isize(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_isize_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_10>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            <TypeParameterizedTest<U> as Register_2<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>>::register(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_11<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_19,
        TestFactoryImplVtable<V>: New_18,
        TestFactoryImplVtable<X>: New_15,
        TestFactoryImplVtable<Z>: New_12,
        TestFactoryImplVtable<T2_2>: New_10,
        TypeParameterizedTest<T2_3>: Register_2<T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_i16(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i16_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_19>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_15::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_12<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
        T2_16: Copy,
        T2_17: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_22,
        TestFactoryImplVtable<V>: New_21,
        TestFactoryImplVtable<X>: New_19,
        TestFactoryImplVtable<Z>: New_18,
        TestFactoryImplVtable<T2_2>: New_15,
        TestFactoryImplVtable<T2_4>: New_12,
        TestFactoryImplVtable<T2_6>: New_10,
        TypeParameterizedTest<T2_7>: Register_2<T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    gtest_support::get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i8_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_22>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_13::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
                T2_14,
                T2_15,
                T2_16,
                T2_17,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_13<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_21,
        TestFactoryImplVtable<V>: New_19,
        TestFactoryImplVtable<X>: New_18,
        TestFactoryImplVtable<Z>: New_15,
        TestFactoryImplVtable<T2_2>: New_12,
        TestFactoryImplVtable<T2_4>: New_10,
        TypeParameterizedTest<T2_5>: Register_2<T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u8(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u8_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_21>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_11::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
                T2_12,
                T2_13,
                T2_14,
                T2_15,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_14<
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
        T2_6: Copy,
        T2_7: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_12,
        TestFactoryImplVtable<V>: New_10,
        TypeParameterizedTest<W>: Register_2<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u32(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u32_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_12>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_10::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_str_15<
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
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_18,
        TestFactoryImplVtable<V>: New_15,
        TestFactoryImplVtable<X>: New_12,
        TestFactoryImplVtable<Z>: New_10,
        TypeParameterizedTest<T2>: Register_2<T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u16(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u16_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_18>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<U>::register_str_9::<
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_10,
                T2_11,
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesU64F32> {
    #[inline]
    pub unsafe fn register_str<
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
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_17,
        TestFactoryImplVtable<U>: New_14,
        TestFactoryImplVtable<V>: New_11,
        TestFactoryImplVtable<W>: New_9,
        TestFactoryImplVtable<X>: New_7,
        TestFactoryImplVtable<Y>: New_5,
        TestFactoryImplVtable<Z>: New_4,
        TestFactoryImplVtable<T2>: New_3,
        TestFactoryImplVtable<T2_2>: New_2,
        TestFactoryImplVtable<T2_3>: New,
        TestFactoryImplVtable<T2_4>: New_8,
        TestFactoryImplVtable<T2_5>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_i64(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i64_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_17>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<TypesI8F32>::register_str::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI8F32> {
    #[inline]
    pub unsafe fn register_str<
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
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_14,
        TestFactoryImplVtable<U>: New_11,
        TestFactoryImplVtable<V>: New_9,
        TestFactoryImplVtable<W>: New_7,
        TestFactoryImplVtable<X>: New_5,
        TestFactoryImplVtable<Y>: New_4,
        TestFactoryImplVtable<Z>: New_3,
        TestFactoryImplVtable<T2>: New_2,
        TestFactoryImplVtable<T2_2>: New,
        TestFactoryImplVtable<T2_3>: New_8,
        TestFactoryImplVtable<T2_4>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u64(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u64_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_14>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<TypesU8F32>::register::<
                U,
                TypesI16F32,
                V,
                TypesU16F32,
                W,
                TypesI32F32,
                X,
                TypesU32F32,
                Y,
                TypesIsizeF32,
                Z,
                TypesUsizeF32,
                T2,
                TypesF32,
                T2_2,
                Types<f32, f64>,
                T2_3,
                T2_4,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesFloat64Type> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_33,
        TestFactoryImplVtable<U>: New_28,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_float32_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_33>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestFloat64Type::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTestFloat64Type {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_28,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_float64_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_28>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesWord64Type> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_34,
        TestFactoryImplVtable<U>: New_29,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_word32_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_34>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestWord64Type::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTestWord64Type {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_29,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_word64_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_29>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types_9<GroupPortableImpl>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_23,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_group_portable_impl(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_23>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesGroupSse2Polyfill> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy, V: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_30,
        TestFactoryImplVtable<U>: New_25,
        TestFactoryImplVtable<V>: New_23,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_group_sse2_impl(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_30>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestGroupSse2Polyfill::register_str::<U, V>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTestGroupSse2Polyfill {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_25,
        TestFactoryImplVtable<U>: New_23,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_group_sse2_polyfill(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_25>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<Types_9<GroupPortableImpl>>::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesU64> {
    #[inline]
    pub unsafe fn register_str<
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
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_26,
        TestFactoryImplVtable<U>: New_24,
        TestFactoryImplVtable<V>: New_22,
        TestFactoryImplVtable<W>: New_21,
        TestFactoryImplVtable<X>: New_19,
        TestFactoryImplVtable<Y>: New_18,
        TestFactoryImplVtable<Z>: New_15,
        TestFactoryImplVtable<T2>: New_12,
        TestFactoryImplVtable<T2_2>: New_10,
        TestFactoryImplVtable<T2_3>: New_20,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_i64(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_i64_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_26>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<TypesI8>::register_str::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI8> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_24,
        TestFactoryImplVtable<U>: New_22,
        TestFactoryImplVtable<V>: New_21,
        TestFactoryImplVtable<W>: New_19,
        TestFactoryImplVtable<X>: New_18,
        TestFactoryImplVtable<Y>: New_15,
        TestFactoryImplVtable<Z>: New_12,
        TestFactoryImplVtable<T2>: New_10,
        TestFactoryImplVtable<T2_2>: New_20,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u64(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u64_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_24>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<TypesU8>::register_str_12::<
                U,
                TypesI16,
                V,
                TypesU16,
                W,
                TypesI32,
                X,
                TypesU32,
                Y,
                TypesIsize,
                Z,
                Types<isize, usize>,
                T2,
                Types_9<usize>,
                T2_2,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(prefix, t.live(), case_name, test_names, index.wrapping_add(1), type_names)
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI64> {
    #[inline]
    pub unsafe fn register_str<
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
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_20,
        TestFactoryImplVtable<U>: New_26,
        TestFactoryImplVtable<V>: New_24,
        TestFactoryImplVtable<W>: New_22,
        TestFactoryImplVtable<X>: New_21,
        TestFactoryImplVtable<Y>: New_19,
        TestFactoryImplVtable<Z>: New_18,
        TestFactoryImplVtable<T2>: New_15,
        TestFactoryImplVtable<T2_2>: New_12,
        TestFactoryImplVtable<T2_3>: New_10,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_usize(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_usize_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_20>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<TypesU64>::register_str::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types_9<usize>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_20,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_usize(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_usize_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_20>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTestU8 {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_31,
        TestFactoryImplVtable<U>: New_27,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u8(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u8_span_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_31>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTest::<Types_9<u16>>::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types_9<u16>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_27,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name_u16(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u16_span_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_27>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTestString {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_32,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_string_convert_json_to_cbor_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_32>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestNone::register(prefix, t.live(), case_name, test_names, index.wrapping_add(1))
        }
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesString> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool
    where
        TestFactoryImplVtable<T>: New_35,
        TestFactoryImplVtable<U>: New_32,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, CodeLocation);
            add_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                prefix,
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        if *prefix.add(0) == 0 { rt::EMPTY.as_ptr() } else { c"/".as_ptr() },
                                    );
                                    t_4.live()
                                },
                                case_name,
                            );
                            t_3.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                VectorStringAllocator::index_const(type_names, index as usize),
            );
            make_and_register_test_info(
                t_5.live(),
                <basic_string<i8>>::c_str({
                    strip_trailing_spaces(t_6.p(), {
                        get_prefix_until_comma(t_7.p(), test_names);
                        t_7.live()
                    });
                    t_6.live()
                }),
                <basic_string<i8>>::c_str({
                    get_type_name(t_8.p());
                    t_8.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    CodeLocation::construct_copy(t_9.p(), code_location);
                    t_9.live()
                },
                get_type_id_u8_vector_convert_json_to_cbor_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    <basic_string<i8>>::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImplVtable<T>>()) as *mut TestFactoryImplVtable<T>,
                    <TestFactoryImplVtable<T> as New_35>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        {
            rt::temp!(t, CodeLocation);
            CodeLocation::construct_move(t.p(), code_location);
            TypeParameterizedTestString::register_str::<U>(
                prefix,
                t.live(),
                case_name,
                test_names,
                index.wrapping_add(1),
                type_names,
            )
        }
    }
}

pub trait Register<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>: Sized {
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool;
}

pub trait Register_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Register<T, U, (), (), (), (), (), (), (), (), (), ()> for TypeParameterizedTestF32
where
    TestFactoryImplVtable<T>: New_8,
    TestFactoryImplVtable<U>: New_6,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool {
        TypeParameterizedTestF32::register_str::<T, U>(prefix, code_location, case_name, test_names, index, type_names)
    }
}

#[cfg(feature = "unittests")]
impl<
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
> Register<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5> for TypeParameterizedTest<TypesU64F32>
where
    TestFactoryImplVtable<T>: New_17,
    TestFactoryImplVtable<U>: New_14,
    TestFactoryImplVtable<V>: New_11,
    TestFactoryImplVtable<W>: New_9,
    TestFactoryImplVtable<X>: New_7,
    TestFactoryImplVtable<Y>: New_5,
    TestFactoryImplVtable<Z>: New_4,
    TestFactoryImplVtable<T2>: New_3,
    TestFactoryImplVtable<T2_2>: New_2,
    TestFactoryImplVtable<T2_3>: New,
    TestFactoryImplVtable<T2_4>: New_8,
    TestFactoryImplVtable<T2_5>: New_6,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool {
        TypeParameterizedTest::<TypesU64F32>::register_str::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
            prefix,
            code_location,
            case_name,
            test_names,
            index,
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    Register_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for TypeParameterizedTest<TypesI64>
where
    TestFactoryImplVtable<T>: New_20,
    TestFactoryImplVtable<U>: New_26,
    TestFactoryImplVtable<V>: New_24,
    TestFactoryImplVtable<W>: New_22,
    TestFactoryImplVtable<X>: New_21,
    TestFactoryImplVtable<Y>: New_19,
    TestFactoryImplVtable<Z>: New_18,
    TestFactoryImplVtable<T2>: New_15,
    TestFactoryImplVtable<T2_2>: New_12,
    TestFactoryImplVtable<T2_3>: New_10,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool {
        TypeParameterizedTest::<TypesI64>::register_str::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            prefix,
            code_location,
            case_name,
            test_names,
            index,
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Register_2<T, (), (), (), (), (), (), (), (), ()> for TypeParameterizedTest<Types_9<usize>>
where
    TestFactoryImplVtable<T>: New_20,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const VectorStringAllocator,
    ) -> bool {
        TypeParameterizedTest::<Types_9<usize>>::register_str::<T>(
            prefix,
            code_location,
            case_name,
            test_names,
            index,
            type_names,
        )
    }
}

/// The base case for the compile time recursion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestNone {
    pub _empty: u8,
}

impl TypeParameterizedTestNone {
    #[inline]
    pub unsafe fn register(p1: *const i8, p2: *mut CodeLocation, p3: *const i8, p4: *const i8, p5: i32) -> bool { true }
}

/// Always returns false.
#[inline]
pub unsafe fn always_false() -> bool { !always_true() }

/// A simple Linear Congruential Generator for generating random
/// numbers with a uniform distribution.  Unlike rand() and srand(), it
/// doesn't use global state (and therefore can't interfere with user
/// code).  Unlike rand_r(), it's portable.  An LCG isn't very random,
/// but it's good enough for our purposes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Random {
    pub state: u32,
}

impl Random {
    pub const MAX_RANGE: u32 = 1 << 31;

    #[inline]
    pub unsafe fn new(seed: u32) -> Self { Self { state: seed } }

    #[inline]
    pub unsafe fn reseed(this: *mut Self, seed: u32) { (*this).state = seed; }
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

pub type FlatTupleElemBaseBool0 = FlatTupleElemBase<FlatTuple_3<bool>, 0, bool>;

pub type FlatTupleElemBaseBool1 = FlatTupleElemBase<FlatTuple_3<bool>, 1, bool>;

pub type FlatTupleElemBaseI32_0I32 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 0, i32>;

pub type FlatTupleElemBaseI32_1I32 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 1, i32>;

pub type FlatTupleElemBaseI32_2I32 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 2, i32>;

pub type FlatTupleElemBaseI32_3 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 3, i32>;

pub type FlatTupleElemBaseI32_4 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 4, i32>;

pub type FlatTupleElemBaseI32_5 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 5, i32>;

pub type FlatTupleElemBaseI32_6 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 6, i32>;

pub type FlatTupleElemBaseI32_7 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 7, i32>;

pub type FlatTupleElemBaseI32_8 = FlatTupleElemBase<FlatTuple_2<i32, i32>, 8, i32>;

pub type FlatTupleElemBaseI32_0 = FlatTupleElemBase<FlatTuple_4<i32>, 0, i32>;

pub type FlatTupleElemBaseI32_1 = FlatTupleElemBase<FlatTuple_4<i32>, 1, i32>;

pub type FlatTupleElemBaseI32_2 = FlatTupleElemBase<FlatTuple_4<i32>, 2, i32>;

pub type FlatTupleElemBaseSharedFlag0 = FlatTupleElemBase<FlatTupleSharedFlagTag, 0, StrongAlias<SharedFlagTag, bool>>;

pub type FlatTupleElemBaseSharedFlag1 = FlatTupleElemBase<FlatTupleSharedFlagTag, 1, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseFlagAndName0 = FlatTupleElemBase<FlatTuple_5<FlagAndName>, 0, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseFlagAndName1 = FlatTupleElemBase<FlatTuple_5<FlagAndName>, 1, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseFlagAndName2 = FlatTupleElemBase<FlatTuple_5<FlagAndName>, 2, FlagAndName>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseFlagAndName3 = FlatTupleElemBase<FlatTuple_5<FlagAndName>, 3, FlagAndName>;

pub type FlatTupleElemBaseMachineType0 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 0, MachineType>;

pub type FlatTupleElemBaseMachineType10 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 10, MachineType>;

pub type FlatTupleElemBaseMachineType1 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 1, MachineType>;

pub type FlatTupleElemBaseMachineType2 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 2, MachineType>;

pub type FlatTupleElemBaseMachineType3 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 3, MachineType>;

pub type FlatTupleElemBaseMachineType4 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 4, MachineType>;

pub type FlatTupleElemBaseMachineType5 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 5, MachineType>;

pub type FlatTupleElemBaseMachineType6 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 6, MachineType>;

pub type FlatTupleElemBaseMachineType7 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 7, MachineType>;

pub type FlatTupleElemBaseMachineType8 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 8, MachineType>;

pub type FlatTupleElemBaseMachineType9 = FlatTupleElemBase<FlatTuple<MachineType, MachineType>, 9, MachineType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseMicrotaskQueueTestConfig0 =
    FlatTupleElemBase<FlatTuple_5<MicrotaskQueueTestConfig>, 0, MicrotaskQueueTestConfig>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseMicrotaskQueueTestConfig1 =
    FlatTupleElemBase<FlatTuple_5<MicrotaskQueueTestConfig>, 1, MicrotaskQueueTestConfig>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseMicrotaskQueueTestConfig2 =
    FlatTupleElemBase<FlatTuple_5<MicrotaskQueueTestConfig>, 2, MicrotaskQueueTestConfig>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseMicrotaskQueueTestConfig3 =
    FlatTupleElemBase<FlatTuple_5<MicrotaskQueueTestConfig>, 3, MicrotaskQueueTestConfig>;

pub type FlatTupleElemBaseFunctionId0 = FlatTupleElemBase<FlatTuple_4<FunctionId>, 0, FunctionId>;

pub type FlatTupleElemBaseFunctionId1 = FlatTupleElemBase<FlatTuple_4<FunctionId>, 1, FunctionId>;

pub type FlatTupleElemBaseFunctionId2 = FlatTupleElemBase<FlatTuple_4<FunctionId>, 2, FunctionId>;

pub type FlatTupleElemBaseWriteBarrierKind0 = FlatTupleElemBase<FlatTuple_3<WriteBarrierKind>, 0, WriteBarrierKind>;

pub type FlatTupleElemBaseWriteBarrierKind1 = FlatTupleElemBase<FlatTuple_3<WriteBarrierKind>, 1, WriteBarrierKind>;

pub type FlatTupleElemBaseAddressType0 = FlatTupleElemBase<FlatTuple_3<AddressType>, 0, AddressType>;

pub type FlatTupleElemBaseAddressType1 = FlatTupleElemBase<FlatTuple_3<AddressType>, 1, AddressType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseCompileType0 = FlatTupleElemBase<FlatTuple_4<CompileType>, 0, CompileType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseCompileType1 = FlatTupleElemBase<FlatTuple_4<CompileType>, 1, CompileType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseCompileType2 = FlatTupleElemBase<FlatTuple_4<CompileType>, 2, CompileType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType0IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 0, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType10IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 10, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType11 =
    FlatTupleElemBase<FlatTupleIndependentValueType, 11, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType1IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 1, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType2IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 2, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType3IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 3, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType4IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 4, IndependentValueType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType5IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 5, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType6IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 6, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType7IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 7, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType8IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 8, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseIndependentValueType9IndependentHeapType =
    FlatTupleElemBase<FlatTupleIndependentValueType, 9, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType0IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 0, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType10 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 10, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType1IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 1, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType2IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 2, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType3IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 3, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType4IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 4, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType5IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 5, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType6IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 6, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType7IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 7, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType8IndependentHeapType_2 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 8, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType9 =
    FlatTupleElemBase<FlatTuple<IndependentValueType, IndependentHeapType>, 9, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType0 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 0, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType1 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 1, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType2 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 2, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType3 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 3, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType4 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 4, IndependentValueType>;

pub type FlatTupleElemBaseIndependentValueType5 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 5, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType6 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 6, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType7 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 7, IndependentHeapType>;

pub type FlatTupleElemBaseIndependentValueType8 =
    FlatTupleElemBase<FlatTuple_2<IndependentValueType, IndependentHeapType>, 8, IndependentHeapType>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseTrapHandlerStyle0 = FlatTupleElemBase<FlatTuple_3<TrapHandlerStyle>, 0, TrapHandlerStyle>;

#[cfg(feature = "unittests")]
pub type FlatTupleElemBaseTrapHandlerStyle1 = FlatTupleElemBase<FlatTuple_3<TrapHandlerStyle>, 1, TrapHandlerStyle>;

impl<Derived: Copy, const I: usize, Arg: Copy> FlatTupleElemBase<Derived, I, Arg> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, t: Arg) -> Self { Self { value: t, _of: std::marker::PhantomData } }
}

#[cfg(feature = "unittests")]
impl<const I: usize> FlatTupleElemBase<FlatTuple_5<FlagAndName>, I, FlagAndName> {
    #[inline]
    pub unsafe fn new_flag_and_name(p1: FlatTupleConstructTag, t: *mut FlagAndName) -> Self {
        Self { value: *t, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase_2<T> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple_3<T>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple_3<T>, 1, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBaseUsize<T, U = IndependentHeapType> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple_2<T, U>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple_2<T, U>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple_2<T, U>, 2, T>,
    pub base_flat_tuple_elem_base___: FlatTupleElemBase<FlatTuple_2<T, U>, 3, T>,
    pub base_flat_tuple_elem_base____: FlatTupleElemBase<FlatTuple_2<T, U>, 4, T>,
    pub base_flat_tuple_elem_base_____: FlatTupleElemBase<FlatTuple_2<T, U>, 5, U>,
    pub base_flat_tuple_elem_base______: FlatTupleElemBase<FlatTuple_2<T, U>, 6, U>,
    pub base_flat_tuple_elem_base_______: FlatTupleElemBase<FlatTuple_2<T, U>, 7, U>,
    pub base_flat_tuple_elem_base________: FlatTupleElemBase<FlatTuple_2<T, U>, 8, U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase1<T> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple_4<T>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple_4<T>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple_4<T>, 2, T>,
}

pub type FlatTupleBaseSharedFlagTag = FlatTupleBase_2<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase0<T> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple_5<T>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple_5<T>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple_5<T>, 2, T>,
    pub base_flat_tuple_elem_base___: FlatTupleElemBase<FlatTuple_5<T>, 3, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase<T, U = IndependentHeapType> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple<T, U>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple<T, U>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple<T, U>, 2, T>,
    pub base_flat_tuple_elem_base___: FlatTupleElemBase<FlatTuple<T, U>, 3, T>,
    pub base_flat_tuple_elem_base____: FlatTupleElemBase<FlatTuple<T, U>, 4, T>,
    pub base_flat_tuple_elem_base_____: FlatTupleElemBase<FlatTuple<T, U>, 5, U>,
    pub base_flat_tuple_elem_base______: FlatTupleElemBase<FlatTuple<T, U>, 6, U>,
    pub base_flat_tuple_elem_base_______: FlatTupleElemBase<FlatTuple<T, U>, 7, U>,
    pub base_flat_tuple_elem_base________: FlatTupleElemBase<FlatTuple<T, U>, 8, U>,
    pub base_flat_tuple_elem_base_________: FlatTupleElemBase<FlatTuple<T, U>, 9, U>,
    pub base_flat_tuple_elem_base__________: FlatTupleElemBase<FlatTuple<T, U>, 10, U>,
}

impl<Args0: Copy> FlatTupleBase_2<Args0> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, args: Args0, args_3: Args0) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple_3<Args0>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple_3<Args0>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
        }
    }
}

impl<Args0: Copy, Args5: Copy> FlatTupleBaseUsize<Args0, Args5> {
    #[inline]
    pub unsafe fn new(
        p1: FlatTupleConstructTag,
        args: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Args0,
        args_6: Args0,
        args_7: Args5,
        args_8: Args5,
        args_9: Args5,
        args_10: Args5,
    ) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
            base_flat_tuple_elem_base__: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 2, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_4,
            ),
            base_flat_tuple_elem_base___: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 3, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_5,
            ),
            base_flat_tuple_elem_base____: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 4, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_6,
            ),
            base_flat_tuple_elem_base_____: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 5, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_7,
            ),
            base_flat_tuple_elem_base______: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 6, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_8,
            ),
            base_flat_tuple_elem_base_______: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 7, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_9,
            ),
            base_flat_tuple_elem_base________: FlatTupleElemBase::<FlatTuple_2<Args0, Args5>, 8, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_10,
            ),
        }
    }
}

impl<Args0: Copy> FlatTupleBase1<Args0> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, args: Args0, args_3: Args0, args_4: Args0) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple_4<Args0>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple_4<Args0>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
            base_flat_tuple_elem_base__: FlatTupleElemBase::<FlatTuple_4<Args0>, 2, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_4,
            ),
        }
    }
}

impl<Args0: Copy, Args5: Copy> FlatTupleBase<Args0, Args5> {
    #[inline]
    pub unsafe fn new(
        p1: FlatTupleConstructTag,
        args: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Args0,
        args_6: Args0,
        args_7: Args5,
        args_8: Args5,
        args_9: Args5,
        args_10: Args5,
        args_11: Args5,
        args_12: Args5,
    ) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
            base_flat_tuple_elem_base__: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 2, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_4,
            ),
            base_flat_tuple_elem_base___: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 3, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_5,
            ),
            base_flat_tuple_elem_base____: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 4, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_6,
            ),
            base_flat_tuple_elem_base_____: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 5, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_7,
            ),
            base_flat_tuple_elem_base______: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 6, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_8,
            ),
            base_flat_tuple_elem_base_______: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 7, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_9,
            ),
            base_flat_tuple_elem_base________: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 8, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_10,
            ),
            base_flat_tuple_elem_base_________: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 9, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_11,
            ),
            base_flat_tuple_elem_base__________: FlatTupleElemBase::<FlatTuple<Args0, Args5>, 10, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_12,
            ),
        }
    }
}

impl<T: Copy> FlatTupleBase_2<T> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base.value }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base_.value }
}

impl<T: Copy, U: Copy> FlatTupleBaseUsize<T, U> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base.value }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base_.value }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base__.value }

    #[inline]
    pub unsafe fn get_3(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base___.value }

    #[inline]
    pub unsafe fn get_4(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base____.value }

    #[inline]
    pub unsafe fn get_5(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base_____.value }

    #[inline]
    pub unsafe fn get_6(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base______.value }

    #[inline]
    pub unsafe fn get_7(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base_______.value }

    #[inline]
    pub unsafe fn get_8(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base________.value }
}

impl<T: Copy> FlatTupleBase1<T> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base.value }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base_.value }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base__.value }
}

impl<T: Copy> FlatTupleBase0<T> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base.value }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base_.value }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base__.value }

    #[inline]
    pub unsafe fn get_3(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base___.value }
}

impl<T: Copy, U: Copy> FlatTupleBase<T, U> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base.value }

    #[inline]
    pub unsafe fn get_10(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base__________.value }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base_.value }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base__.value }

    #[inline]
    pub unsafe fn get_3(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base___.value }

    #[inline]
    pub unsafe fn get_4(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base____.value }

    #[inline]
    pub unsafe fn get_5(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base_____.value }

    #[inline]
    pub unsafe fn get_6(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base______.value }

    #[inline]
    pub unsafe fn get_7(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base_______.value }

    #[inline]
    pub unsafe fn get_8(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base________.value }

    #[inline]
    pub unsafe fn get_9(this: *const Self) -> *const U { &raw const (*this).base_flat_tuple_elem_base_________.value }
}

pub trait New_36<T>: Sized {
    unsafe fn new(p1: FlatTupleConstructTag, args: T, args_3: T, args_4: T, args_5: T) -> Self;
}

#[cfg(feature = "unittests")]
impl New_36<*mut FlagAndName> for FlatTupleBase0<FlagAndName> {
    #[inline(always)]
    unsafe fn new(
        p1: FlatTupleConstructTag,
        args: *mut FlagAndName,
        args_3: *mut FlagAndName,
        args_4: *mut FlagAndName,
        args_5: *mut FlagAndName,
    ) -> Self {
        FlatTupleBase0::<FlagAndName>::new(p1, args, args_3, args_4, args_5)
    }
}

#[cfg(feature = "unittests")]
impl New_36<MicrotaskQueueTestConfig> for FlatTupleBase0<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn new(
        p1: FlatTupleConstructTag,
        args: MicrotaskQueueTestConfig,
        args_3: MicrotaskQueueTestConfig,
        args_4: MicrotaskQueueTestConfig,
        args_5: MicrotaskQueueTestConfig,
    ) -> Self {
        FlatTupleBase0::<MicrotaskQueueTestConfig>::new(p1, args, args_3, args_4, args_5)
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
pub struct FlatTuple_3<T0> {
    pub base: FlatTupleBase_2<T0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple_2<T0, T5> {
    pub base: FlatTupleBaseUsize<T0, T5>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple_4<T0> {
    pub base: FlatTupleBase1<T0>,
}

pub type FlatTupleSharedFlagTag = FlatTuple_3<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple_5<T0> {
    pub base: FlatTupleBase0<T0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple<T0, T5> {
    pub base: FlatTupleBase<T0, T5>,
}

impl<T0: Copy> FlatTuple_3<T0> {
    #[inline]
    pub unsafe fn new(tag: FlatTupleConstructTag, args: T0, args_3: T0) -> Self {
        Self { base: FlatTupleBase_2::<T0>::new(tag, args, args_3) }
    }
}

impl<T0: Copy, T5: Copy> FlatTuple_2<T0, T5> {
    #[inline]
    pub unsafe fn new(
        tag: FlatTupleConstructTag,
        args: T0,
        args_3: T0,
        args_4: T0,
        args_5: T0,
        args_6: T0,
        args_7: T5,
        args_8: T5,
        args_9: T5,
        args_10: T5,
    ) -> Self {
        Self {
            base: FlatTupleBaseUsize::<T0, T5>::new(
                tag, args, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
            ),
        }
    }
}

impl<T0: Copy> FlatTuple_4<T0> {
    #[inline]
    pub unsafe fn new(tag: FlatTupleConstructTag, args: T0, args_3: T0, args_4: T0) -> Self {
        Self { base: FlatTupleBase1::<T0>::new(tag, args, args_3, args_4) }
    }
}

impl<T0: Copy> FlatTuple_5<T0> {
    #[inline]
    pub unsafe fn new<T: Copy>(tag: FlatTupleConstructTag, args: T, args_3: T, args_4: T, args_5: T) -> Self
    where
        FlatTupleBase0<T0>: New_36<T>,
    {
        Self { base: <FlatTupleBase0<T0> as New_36<T>>::new(tag, args, args_3, args_4, args_5) }
    }
}

impl<T0: Copy, T5: Copy> FlatTuple<T0, T5> {
    #[inline]
    pub unsafe fn new(
        tag: FlatTupleConstructTag,
        args: T0,
        args_3: T0,
        args_4: T0,
        args_5: T0,
        args_6: T0,
        args_7: T5,
        args_8: T5,
        args_9: T5,
        args_10: T5,
        args_11: T5,
        args_12: T5,
    ) -> Self {
        Self {
            base: FlatTupleBase::<T0, T5>::new(
                tag, args, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            ),
        }
    }
}
