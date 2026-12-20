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

use crate::lib::memory::{Delete, allocator};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::{add_copy, add_str_string, eq_str, strchr_str, string};
use crate::lib::vector::vector;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::objects::swiss_hash_table_helpers::{GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill};
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType};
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
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::streamable_to_string;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, is_space, strip_trailing_spaces,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, is_true, make_and_register_test_info};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::hashing_unittest::{
    HashingTestBitEqualToImpliesSameBitHashTest, HashingTestBitEqualToTest, HashingTestEqualToImpliesSameHashCodeTest,
    HashingTestHashEqualsHashValueTest, HashingTestHashIsOkishTest, HashingTestHashIsStatelessTest,
    HashingTestHashSpanUsesHashRangeTest, HashingTestHashValueArrayUsesHashRangeTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{
    FloatTyperTestDivideTest, FloatTyperTestSetWithSpecialsAndOverflowTest, WordTyperTestAddTest,
    WordTyperTestWidenExponentialTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_f32, get_type_id_f64, get_type_id_float32_type, get_type_id_float64_type,
    get_type_id_group_portable_impl, get_type_id_group_sse2_impl, get_type_id_group_sse2_polyfill,
    get_type_id_i16_hashing_test, get_type_id_i16_utils_test, get_type_id_i32_hashing_test, get_type_id_i32_utils_test,
    get_type_id_i64_hashing_test, get_type_id_i64_utils_test, get_type_id_i8_hashing_test, get_type_id_i8_utils_test,
    get_type_id_isize_hashing_test, get_type_id_isize_utils_test, get_type_id_large, get_type_id_small,
    get_type_id_string_convert_json_to_cbor_test, get_type_id_u16_hashing_test, get_type_id_u16_span_test,
    get_type_id_u16_utils_test, get_type_id_u32_hashing_test, get_type_id_u32_utils_test, get_type_id_u64_hashing_test,
    get_type_id_u64_utils_test, get_type_id_u8_convert_json_to_cbor_test, get_type_id_u8_hashing_test,
    get_type_id_u8_span_test, get_type_id_u8_utils_test, get_type_id_usize_hashing_test, get_type_id_usize_utils_test,
    get_type_id_word32_type, get_type_id_word64_type,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    Large, MinorGCTestForTypeGenerationalBarrierDeferredTracingTest,
    MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest,
    MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest, MinorGCTestForTypeMinorCollectionTest,
    MinorGCTestForTypeOldObjectIsNotVisitedTest, MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest,
    MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest,
    MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest, MinorGCTestForTypeStickyBitsTest, Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_hash_table_helpers_unittest::{
    SwissTableGroupTestEmptyGroupTest, SwissTableGroupTestMatchEmptyTest, SwissTableGroupTestMatchTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{
    CountersMode, SharedHeapEmptyTestPlatform, WithInternalIsolateMixin, WithIsolateMixin, WithIsolateScopeMixin,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::utils::utils_unittest::{UtilsTestSaturateAddTest, UtilsTestSaturateSubTest};
#[cfg(feature = "unittests")]
use crate::testing::gtest_support;
#[cfg(feature = "unittests")]
use crate::testing::gtest_support::{
    get_type_name_f32, get_type_name_f64, get_type_name_i16, get_type_name_i32, get_type_name_i64, get_type_name_isize,
    get_type_name_u16, get_type_name_u32, get_type_name_u64, get_type_name_u8, get_type_name_usize,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    GtestTypeParamsMinorGCTestForType, Types, Types0, Types10, Types11, Types12, Types13, Types14, Types15, Types16,
    Types17, Types2, Types3, Types4, Types5, Types6, Types7, Types8, Types9, TypesF32, TypesF64, TypesI16, TypesI32,
    TypesI32F32, TypesI8CharTraits, TypesIsize, TypesIsizeF32, TypesIsizeI64F32, TypesU16, TypesU16F32, TypesU16_2,
    TypesU32, TypesU32F32, TypesU32I64F32, TypesU32_2, TypesUsize, TypesUsizeF32, TypesUsizeI64F32, get_type_name,
};
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::cbor_test::AppendString8EntryToMapTestAppendThreeEntriesTest;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::json_test::{
    ConvertJSONToCBORTestRoundTripValidJson16Test, ConvertJSONToCBORTestRoundTripValidJsonTest,
};
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::span_test::{
    SpanTestEmptyTest, SpanTestFiveItemsTest, SpanTestSingleItemTest,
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

pub type Double = FloatingPoint<f64, usize>;

pub type Float = FloatingPoint<f32>;

impl Double {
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

impl Float {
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

/// Defines the abstract factory interface that creates instances
/// of a Test object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryBase {
    pub vptr: *const rt::Table,
}

impl TestFactoryBase {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TestFactoryBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    pub unsafe fn create_test_by_pointer(p0: *mut Self) -> *mut Test {
        ((**(p0 as *const *const TestFactoryBaseVtable)).create_test)(p0)
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(TEST_FACTORY_BASE_VTABLE) } }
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
pub struct TestFactoryImpl<TestClass> {
    pub base: TestFactoryBase,
    pub _of: std::marker::PhantomData<TestClass>,
}

impl<TestClass: Copy> TestFactoryImpl<TestClass> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const TestFactoryImplVtable<TestClass>)).delete)(this)
    }
}

impl TestFactoryImpl<ActiveSystemPagesTestAddFullBitsetTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_add_full_bitset_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE);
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

impl TestFactoryImpl<ActiveSystemPagesTestAddUnalignedRangeTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_add_unaligned_range_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE);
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

impl TestFactoryImpl<ActiveSystemPagesTestAddTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_add_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE);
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

impl TestFactoryImpl<ActiveSystemPagesTestClearTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE);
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

impl TestFactoryImpl<ActiveSystemPagesTestReduceFullBitsetTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_reduce_full_bitset_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE);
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

impl TestFactoryImpl<ActiveSystemPagesTestReduceTest> {
    #[inline]
    pub unsafe fn new_active_system_pages_test_reduce_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE);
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

impl TestFactoryImpl<BasicSlotSetInsertAndLookup1Test> {
    #[inline]
    pub unsafe fn new_basic_slot_set_insert_and_lookup1_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE);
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

impl TestFactoryImpl<BasicSlotSetInsertAndLookup2Test> {
    #[inline]
    pub unsafe fn new_basic_slot_set_insert_and_lookup2_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE);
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

impl TestFactoryImpl<BasicSlotSetIterateFromHalfwayTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_iterate_from_halfway_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE);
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

impl TestFactoryImpl<BasicSlotSetIterateTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_iterate_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_TEST_VTABLE);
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

impl TestFactoryImpl<BasicSlotSetRemoveRangeTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_remove_range_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE);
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

impl TestFactoryImpl<BasicSlotSetRemoveTest> {
    #[inline]
    pub unsafe fn new_basic_slot_set_remove_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestClearTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestEmptyTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_empty_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestInitialAsAverageTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_initial_as_average_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestMakeBytesAndDurationTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_make_bytes_and_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestMaxSpeedTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_max_speed_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestMinSpeedTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_min_speed_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestRingBufferAverageTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_ring_buffer_average_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE);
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

impl TestFactoryImpl<BytesAndDurationTestSelectedDurationTest> {
    #[inline]
    pub unsafe fn new_bytes_and_duration_test_selected_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE);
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test()
    -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE);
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(
            TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE
        );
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_behind_schedule_returns_delta_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            rt::table!(TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE);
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestEmptyStepDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_empty_step_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            rt::table!(TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE);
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_first_step_returns_default_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(
            TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE
        );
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestGetCurrentStepInfoTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_get_current_step_info_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            rt::table!(TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE);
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(
            TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE
        );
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

impl TestFactoryImpl<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest> {
    #[inline]
    pub unsafe fn new_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(
            TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE
        );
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

impl TestFactoryImpl<SmoothedBytesAndDurationUpdateTest> {
    #[inline]
    pub unsafe fn new_smoothed_bytes_and_duration_update_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE);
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

impl TestFactoryImpl<SmoothedBytesAndDurationZeroDeltaTest> {
    #[inline]
    pub unsafe fn new_smoothed_bytes_and_duration_zero_delta_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestClearTest> {
    #[inline]
    pub unsafe fn new_work_list_test_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_CLEAR_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestCreateEmptyTest> {
    #[inline]
    pub unsafe fn new_work_list_test_create_empty_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestFlushToGlobalPopSegmentTest> {
    #[inline]
    pub unsafe fn new_work_list_test_flush_to_global_pop_segment_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestFlushToGlobalPushSegmentTest> {
    #[inline]
    pub unsafe fn new_work_list_test_flush_to_global_push_segment_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestGlobalUpdateNullTest> {
    #[inline]
    pub unsafe fn new_work_list_test_global_update_null_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestGlobalUpdateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_global_update_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestLocalClearTest> {
    #[inline]
    pub unsafe fn new_work_list_test_local_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestLocalPushPopTest> {
    #[inline]
    pub unsafe fn new_work_list_test_local_push_pop_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestLocalPushStaysPrivateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_local_push_stays_private_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestMergeGlobalPoolTest> {
    #[inline]
    pub unsafe fn new_work_list_test_merge_global_pool_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestMultipleSegmentsStolenTest> {
    #[inline]
    pub unsafe fn new_work_list_test_multiple_segments_stolen_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentClearTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_clear_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentCreateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_create_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentIsEmptyTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_is_empty_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentIsFullTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_is_full_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentPushPopTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_push_pop_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentPushTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_push_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentUpdateFalseTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_update_false_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSegmentUpdateTest> {
    #[inline]
    pub unsafe fn new_work_list_test_segment_update_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE);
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

impl TestFactoryImpl<WorkListTestSingleSegmentStealTest> {
    #[inline]
    pub unsafe fn new_work_list_test_single_segment_steal_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE);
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

#[cfg(feature = "unittests")]
pub type TestFactoryImplAppendString8EntryToMapTestAppendThreeEntriesTest =
    TestFactoryImpl<AppendString8EntryToMapTestAppendThreeEntriesTest<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplConvertJSONToCBORTestRoundTripValidJson16Test =
    TestFactoryImpl<ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplConvertJSONToCBORTestRoundTripValidJsonTest =
    TestFactoryImpl<ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>>>;

impl<TestClass: Copy> Delete<(), (), ()> for TestFactoryImpl<TestClass> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { TestFactoryImpl::<TestClass>::delete(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large>>::new_large_minor_gc_test_for_type_generational_barrier_deferred_tracing_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small>>::new_small_minor_gc_test_for_type_generational_barrier_deferred_tracing_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large>>::new_large_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small>>::new_small_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large>>::new_large_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small>>::new_small_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeMinorCollectionTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeMinorCollectionTest<Large>>::new_large_minor_gc_test_for_type_minor_collection_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeMinorCollectionTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeMinorCollectionTest<Small>>::new_small_minor_gc_test_for_type_minor_collection_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeOldObjectIsNotVisitedTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeOldObjectIsNotVisitedTest<Large>>::new_large_minor_gc_test_for_type_old_object_is_not_visited_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeOldObjectIsNotVisitedTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeOldObjectIsNotVisitedTest<Small>>::new_small_minor_gc_test_for_type_old_object_is_not_visited_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large>>::new_large_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small>>::new_small_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large>>::new_large_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small>>::new_small_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large>>::new_large_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small>>::new_small_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeStickyBitsTest<Large>> as New_13: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeStickyBitsTest<Large>>::new_large_minor_gc_test_for_type_sticky_bits_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<MinorGCTestForTypeStickyBitsTest<Small>> as New_16: new() -> Self = TestFactoryImpl::<MinorGCTestForTypeStickyBitsTest<Small>>::new_small_minor_gc_test_for_type_sticky_bits_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<f64>>::new_f64_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<f32>>::new_f32_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<i32>>::new_i32_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<i64>>::new_i64_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<isize>>::new_isize_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<i16>>::new_i16_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<i8>>::new_i8_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<u8>>::new_u8_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<u32>>::new_u32_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<u64>>::new_u64_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<usize>>::new_usize_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToImpliesSameBitHashTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToImpliesSameBitHashTest<u16>>::new_u16_hashing_test_bit_equal_to_implies_same_bit_hash_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<f64>>::new_f64_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<f32>>::new_f32_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<i32>>::new_i32_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<i64>>::new_i64_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<isize>>::new_isize_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<i16>>::new_i16_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<i8>>::new_i8_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<u8>>::new_u8_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<u32>>::new_u32_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<u64>>::new_u64_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<usize>>::new_usize_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestBitEqualToTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestBitEqualToTest<u16>>::new_u16_hashing_test_bit_equal_to_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<f64>>::new_f64_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<f32>>::new_f32_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<i32>>::new_i32_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<i64>>::new_i64_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<isize>>::new_isize_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<i16>>::new_i16_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<i8>>::new_i8_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<u8>>::new_u8_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<u32>>::new_u32_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<u64>>::new_u64_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<usize>>::new_usize_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestEqualToImpliesSameHashCodeTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestEqualToImpliesSameHashCodeTest<u16>>::new_u16_hashing_test_equal_to_implies_same_hash_code_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<f64>>::new_f64_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<f32>>::new_f32_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<i32>>::new_i32_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<i64>>::new_i64_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<isize>>::new_isize_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<i16>>::new_i16_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<i8>>::new_i8_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<u8>>::new_u8_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<u32>>::new_u32_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<u64>>::new_u64_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<usize>>::new_usize_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashEqualsHashValueTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestHashEqualsHashValueTest<u16>>::new_u16_hashing_test_hash_equals_hash_value_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<f64>>::new_f64_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<f32>>::new_f32_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<i32>>::new_i32_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<i64>>::new_i64_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<isize>>::new_isize_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<i16>>::new_i16_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<i8>>::new_i8_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<u8>>::new_u8_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<u32>>::new_u32_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<u64>>::new_u64_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<usize>>::new_usize_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsOkishTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestHashIsOkishTest<u16>>::new_u16_hashing_test_hash_is_okish_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<f64>>::new_f64_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<f32>>::new_f32_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<i32>>::new_i32_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<i64>>::new_i64_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<isize>>::new_isize_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<i16>>::new_i16_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<i8>>::new_i8_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<u8>>::new_u8_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<u32>>::new_u32_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<u64>>::new_u64_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<usize>>::new_usize_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashIsStatelessTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestHashIsStatelessTest<u16>>::new_u16_hashing_test_hash_is_stateless_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<f64>>::new_f64_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<f32>>::new_f32_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<i32>>::new_i32_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<i64>>::new_i64_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<isize>>::new_isize_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<i16>>::new_i16_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<i8>>::new_i8_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<u8>>::new_u8_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<u32>>::new_u32_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<u64>>::new_u64_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<usize>>::new_usize_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashSpanUsesHashRangeTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestHashSpanUsesHashRangeTest<u16>>::new_u16_hashing_test_hash_span_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<f64>> as New_6: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<f64>>::new_f64_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<f32>> as New_8: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<f32>>::new_f32_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<i32>> as New_4: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<i32>>::new_i32_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<i64>> as New_17: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<i64>>::new_i64_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<isize>> as New_2: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<isize>>::new_isize_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<i16>> as New_7: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<i16>>::new_i16_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<i8>> as New_11: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<i8>>::new_i8_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<u8>> as New_9: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<u8>>::new_u8_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<u32>> as New_3: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<u32>>::new_u32_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<u64>> as New_14: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<u64>>::new_u64_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<usize>> as New: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<usize>>::new_usize_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<HashingTestHashValueArrayUsesHashRangeTest<u16>> as New_5: new() -> Self = TestFactoryImpl::<HashingTestHashValueArrayUsesHashRangeTest<u16>>::new_u16_hashing_test_hash_value_array_uses_hash_range_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<FloatTyperTestDivideTest<Float32Type>> as New_33: new() -> Self = TestFactoryImpl::<FloatTyperTestDivideTest<Float32Type>>::new_float32_type_float_typer_test_divide_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<FloatTyperTestDivideTest<Float64Type>> as New_28: new() -> Self = TestFactoryImpl::<FloatTyperTestDivideTest<Float64Type>>::new_float64_type_float_typer_test_divide_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type>> as New_33: new() -> Self = TestFactoryImpl::<FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type>>::new_float32_type_float_typer_test_set_with_specials_and_overflow_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type>> as New_28: new() -> Self = TestFactoryImpl::<FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type>>::new_float64_type_float_typer_test_set_with_specials_and_overflow_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<WordTyperTestAddTest<Word32Type>> as New_34: new() -> Self = TestFactoryImpl::<WordTyperTestAddTest<Word32Type>>::new_word32_type_word_typer_test_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<WordTyperTestAddTest<Word64Type>> as New_29: new() -> Self = TestFactoryImpl::<WordTyperTestAddTest<Word64Type>>::new_word64_type_word_typer_test_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<WordTyperTestWidenExponentialTest<Word32Type>> as New_34: new() -> Self = TestFactoryImpl::<WordTyperTestWidenExponentialTest<Word32Type>>::new_word32_type_word_typer_test_widen_exponential_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<WordTyperTestWidenExponentialTest<Word64Type>> as New_29: new() -> Self = TestFactoryImpl::<WordTyperTestWidenExponentialTest<Word64Type>>::new_word64_type_word_typer_test_widen_exponential_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>> as New_23: new() -> Self = TestFactoryImpl::<SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>>::new_group_portable_impl_swiss_table_group_test_empty_group_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>> as New_30: new() -> Self = TestFactoryImpl::<SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>>::new_group_sse2_impl_swiss_table_group_test_empty_group_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>> as New_25: new() -> Self = TestFactoryImpl::<SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>>::new_group_sse2_polyfill_swiss_table_group_test_empty_group_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestMatchEmptyTest<GroupPortableImpl>> as New_23: new() -> Self = TestFactoryImpl::<SwissTableGroupTestMatchEmptyTest<GroupPortableImpl>>::new_group_portable_impl_swiss_table_group_test_match_empty_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestMatchEmptyTest<GroupSse2Impl>> as New_30: new() -> Self = TestFactoryImpl::<SwissTableGroupTestMatchEmptyTest<GroupSse2Impl>>::new_group_sse2_impl_swiss_table_group_test_match_empty_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill>> as New_25: new() -> Self = TestFactoryImpl::<SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill>>::new_group_sse2_polyfill_swiss_table_group_test_match_empty_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestMatchTest<GroupPortableImpl>> as New_23: new() -> Self = TestFactoryImpl::<SwissTableGroupTestMatchTest<GroupPortableImpl>>::new_group_portable_impl_swiss_table_group_test_match_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestMatchTest<GroupSse2Impl>> as New_30: new() -> Self = TestFactoryImpl::<SwissTableGroupTestMatchTest<GroupSse2Impl>>::new_group_sse2_impl_swiss_table_group_test_match_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SwissTableGroupTestMatchTest<GroupSse2Polyfill>> as New_25: new() -> Self = TestFactoryImpl::<SwissTableGroupTestMatchTest<GroupSse2Polyfill>>::new_group_sse2_polyfill_swiss_table_group_test_match_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<i32>> as New_15: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<i32>>::new_i32_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<i64>> as New_26: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<i64>>::new_i64_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<isize>> as New_10: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<isize>>::new_isize_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<i16>> as New_19: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<i16>>::new_i16_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<i8>> as New_22: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<i8>>::new_i8_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<u8>> as New_21: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<u8>>::new_u8_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<u32>> as New_12: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<u32>>::new_u32_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<u64>> as New_24: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<u64>>::new_u64_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<usize>> as New_20: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<usize>>::new_usize_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateAddTest<u16>> as New_18: new() -> Self = TestFactoryImpl::<UtilsTestSaturateAddTest<u16>>::new_u16_utils_test_saturate_add_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<i32>> as New_15: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<i32>>::new_i32_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<i64>> as New_26: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<i64>>::new_i64_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<isize>> as New_10: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<isize>>::new_isize_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<i16>> as New_19: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<i16>>::new_i16_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<i8>> as New_22: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<i8>>::new_i8_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<u8>> as New_21: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<u8>>::new_u8_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<u32>> as New_12: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<u32>>::new_u32_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<u64>> as New_24: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<u64>>::new_u64_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<usize>> as New_20: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<usize>>::new_usize_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<UtilsTestSaturateSubTest<u16>> as New_18: new() -> Self = TestFactoryImpl::<UtilsTestSaturateSubTest<u16>>::new_u16_utils_test_saturate_sub_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SpanTestEmptyTest<u8>> as New_31: new() -> Self = TestFactoryImpl::<SpanTestEmptyTest<u8>>::new_u8_span_test_empty_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SpanTestEmptyTest<u16>> as New_27: new() -> Self = TestFactoryImpl::<SpanTestEmptyTest<u16>>::new_u16_span_test_empty_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SpanTestFiveItemsTest<u8>> as New_31: new() -> Self = TestFactoryImpl::<SpanTestFiveItemsTest<u8>>::new_u8_span_test_five_items_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SpanTestFiveItemsTest<u16>> as New_27: new() -> Self = TestFactoryImpl::<SpanTestFiveItemsTest<u16>>::new_u16_span_test_five_items_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SpanTestSingleItemTest<u8>> as New_31: new() -> Self = TestFactoryImpl::<SpanTestSingleItemTest<u8>>::new_u8_span_test_single_item_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<SpanTestSingleItemTest<u16>> as New_27: new() -> Self = TestFactoryImpl::<SpanTestSingleItemTest<u16>>::new_u16_span_test_single_item_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<ConvertJSONToCBORTestRoundTripValidJson16Test<string>> as New_32: new() -> Self = TestFactoryImpl::<ConvertJSONToCBORTestRoundTripValidJson16Test<string>>::new_string_convert_json_to_cbor_test_round_trip_valid_json16_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImplConvertJSONToCBORTestRoundTripValidJson16Test as New_35: new() -> Self = Self::new_u8_convert_json_to_cbor_test_round_trip_valid_json16_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImpl<ConvertJSONToCBORTestRoundTripValidJsonTest<string>> as New_32: new() -> Self = TestFactoryImpl::<ConvertJSONToCBORTestRoundTripValidJsonTest<string>>::new_string_convert_json_to_cbor_test_round_trip_valid_json_test);
#[cfg(feature = "unittests")]
rt::forward!(TestFactoryImplConvertJSONToCBORTestRoundTripValidJsonTest as New_35: new() -> Self = Self::new_u8_convert_json_to_cbor_test_round_trip_valid_json_test);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImplVtable<TestClass> {
    pub destroy: unsafe fn(*mut TestFactoryImpl<TestClass>),
    pub delete: unsafe fn(*mut TestFactoryImpl<TestClass>),
    pub create_test: unsafe fn(*mut TestFactoryImpl<TestClass>) -> *mut Test,
    pub _of: std::marker::PhantomData<TestClass>,
}

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<ActiveSystemPagesTestAddFullBitsetTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<ActiveSystemPagesTestAddFullBitsetTest> { destroy: TestFactoryImpl::<ActiveSystemPagesTestAddFullBitsetTest>::destroy_active_system_pages_test_add_full_bitset_test, delete: |p0| unsafe {
        TestFactoryImpl::<ActiveSystemPagesTestAddFullBitsetTest>::destroy_active_system_pages_test_add_full_bitset_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<ActiveSystemPagesTestAddFullBitsetTest>::create_test_active_system_pages_test_add_full_bitset_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<ActiveSystemPagesTestAddUnalignedRangeTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<ActiveSystemPagesTestAddUnalignedRangeTest> { destroy: TestFactoryImpl::<ActiveSystemPagesTestAddUnalignedRangeTest>::destroy_active_system_pages_test_add_unaligned_range_test, delete: |p0| unsafe {
        TestFactoryImpl::<ActiveSystemPagesTestAddUnalignedRangeTest>::destroy_active_system_pages_test_add_unaligned_range_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<ActiveSystemPagesTestAddUnalignedRangeTest>::create_test_active_system_pages_test_add_unaligned_range_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<ActiveSystemPagesTestAddTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<ActiveSystemPagesTestAddTest> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTestAddTest>::destroy_active_system_pages_test_add_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTestAddTest>::destroy_active_system_pages_test_add_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<ActiveSystemPagesTestAddTest>::create_test_active_system_pages_test_add_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<ActiveSystemPagesTestClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<ActiveSystemPagesTestClearTest> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTestClearTest>::destroy_active_system_pages_test_clear_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTestClearTest>::destroy_active_system_pages_test_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<ActiveSystemPagesTestClearTest>::create_test_active_system_pages_test_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<ActiveSystemPagesTestReduceFullBitsetTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<ActiveSystemPagesTestReduceFullBitsetTest> { destroy: TestFactoryImpl::<ActiveSystemPagesTestReduceFullBitsetTest>::destroy_active_system_pages_test_reduce_full_bitset_test, delete: |p0| unsafe {
        TestFactoryImpl::<ActiveSystemPagesTestReduceFullBitsetTest>::destroy_active_system_pages_test_reduce_full_bitset_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<ActiveSystemPagesTestReduceFullBitsetTest>::create_test_active_system_pages_test_reduce_full_bitset_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<ActiveSystemPagesTestReduceTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<ActiveSystemPagesTestReduceTest> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTestReduceTest>::destroy_active_system_pages_test_reduce_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTestReduceTest>::destroy_active_system_pages_test_reduce_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<ActiveSystemPagesTestReduceTest>::create_test_active_system_pages_test_reduce_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BasicSlotSetInsertAndLookup1Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BasicSlotSetInsertAndLookup1Test> {
        destroy: TestFactoryImpl::<BasicSlotSetInsertAndLookup1Test>::destroy_basic_slot_set_insert_and_lookup1_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSetInsertAndLookup1Test>::destroy_basic_slot_set_insert_and_lookup1_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<BasicSlotSetInsertAndLookup1Test>::create_test_basic_slot_set_insert_and_lookup1_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BasicSlotSetInsertAndLookup2Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BasicSlotSetInsertAndLookup2Test> {
        destroy: TestFactoryImpl::<BasicSlotSetInsertAndLookup2Test>::destroy_basic_slot_set_insert_and_lookup2_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSetInsertAndLookup2Test>::destroy_basic_slot_set_insert_and_lookup2_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<BasicSlotSetInsertAndLookup2Test>::create_test_basic_slot_set_insert_and_lookup2_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BasicSlotSetIterateFromHalfwayTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BasicSlotSetIterateFromHalfwayTest> {
        destroy:
            TestFactoryImpl::<BasicSlotSetIterateFromHalfwayTest>::destroy_basic_slot_set_iterate_from_halfway_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSetIterateFromHalfwayTest>::destroy_basic_slot_set_iterate_from_halfway_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<BasicSlotSetIterateFromHalfwayTest>::create_test_basic_slot_set_iterate_from_halfway_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_ITERATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BasicSlotSetIterateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BasicSlotSetIterateTest> {
        destroy: TestFactoryImpl::<BasicSlotSetIterateTest>::destroy_basic_slot_set_iterate_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSetIterateTest>::destroy_basic_slot_set_iterate_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<BasicSlotSetIterateTest>::create_test_basic_slot_set_iterate_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BasicSlotSetRemoveRangeTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BasicSlotSetRemoveRangeTest> {
        destroy: TestFactoryImpl::<BasicSlotSetRemoveRangeTest>::destroy_basic_slot_set_remove_range_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSetRemoveRangeTest>::destroy_basic_slot_set_remove_range_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<BasicSlotSetRemoveRangeTest>::create_test_basic_slot_set_remove_range_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BASIC_SLOT_SET_REMOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BasicSlotSetRemoveTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BasicSlotSetRemoveTest> {
        destroy: TestFactoryImpl::<BasicSlotSetRemoveTest>::destroy_basic_slot_set_remove_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSetRemoveTest>::destroy_basic_slot_set_remove_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<BasicSlotSetRemoveTest>::create_test_basic_slot_set_remove_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BytesAndDurationTestClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BytesAndDurationTestClearTest> {
        destroy: TestFactoryImpl::<BytesAndDurationTestClearTest>::destroy_bytes_and_duration_test_clear_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTestClearTest>::destroy_bytes_and_duration_test_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<BytesAndDurationTestClearTest>::create_test_bytes_and_duration_test_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BytesAndDurationTestEmptyTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BytesAndDurationTestEmptyTest> {
        destroy: TestFactoryImpl::<BytesAndDurationTestEmptyTest>::destroy_bytes_and_duration_test_empty_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTestEmptyTest>::destroy_bytes_and_duration_test_empty_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<BytesAndDurationTestEmptyTest>::create_test_bytes_and_duration_test_empty_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<BytesAndDurationTestInitialAsAverageTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<BytesAndDurationTestInitialAsAverageTest> { destroy: TestFactoryImpl::<BytesAndDurationTestInitialAsAverageTest>::destroy_bytes_and_duration_test_initial_as_average_test, delete: |p0| unsafe {
        TestFactoryImpl::<BytesAndDurationTestInitialAsAverageTest>::destroy_bytes_and_duration_test_initial_as_average_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<BytesAndDurationTestInitialAsAverageTest>::create_test_bytes_and_duration_test_initial_as_average_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<BytesAndDurationTestMakeBytesAndDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<BytesAndDurationTestMakeBytesAndDurationTest> { destroy: TestFactoryImpl::<BytesAndDurationTestMakeBytesAndDurationTest>::destroy_bytes_and_duration_test_make_bytes_and_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<BytesAndDurationTestMakeBytesAndDurationTest>::destroy_bytes_and_duration_test_make_bytes_and_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<BytesAndDurationTestMakeBytesAndDurationTest>::create_test_bytes_and_duration_test_make_bytes_and_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BytesAndDurationTestMaxSpeedTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BytesAndDurationTestMaxSpeedTest> {
        destroy: TestFactoryImpl::<BytesAndDurationTestMaxSpeedTest>::destroy_bytes_and_duration_test_max_speed_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTestMaxSpeedTest>::destroy_bytes_and_duration_test_max_speed_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<BytesAndDurationTestMaxSpeedTest>::create_test_bytes_and_duration_test_max_speed_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<BytesAndDurationTestMinSpeedTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<BytesAndDurationTestMinSpeedTest> {
        destroy: TestFactoryImpl::<BytesAndDurationTestMinSpeedTest>::destroy_bytes_and_duration_test_min_speed_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTestMinSpeedTest>::destroy_bytes_and_duration_test_min_speed_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<BytesAndDurationTestMinSpeedTest>::create_test_bytes_and_duration_test_min_speed_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<BytesAndDurationTestRingBufferAverageTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<BytesAndDurationTestRingBufferAverageTest> { destroy: TestFactoryImpl::<BytesAndDurationTestRingBufferAverageTest>::destroy_bytes_and_duration_test_ring_buffer_average_test, delete: |p0| unsafe {
        TestFactoryImpl::<BytesAndDurationTestRingBufferAverageTest>::destroy_bytes_and_duration_test_ring_buffer_average_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<BytesAndDurationTestRingBufferAverageTest>::create_test_bytes_and_duration_test_ring_buffer_average_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<BytesAndDurationTestSelectedDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<BytesAndDurationTestSelectedDurationTest> { destroy: TestFactoryImpl::<BytesAndDurationTestSelectedDurationTest>::destroy_bytes_and_duration_test_selected_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<BytesAndDurationTestSelectedDurationTest>::destroy_bytes_and_duration_test_selected_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<BytesAndDurationTestSelectedDurationTest>::create_test_bytes_and_duration_test_selected_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::create_test_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::create_test_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::destroy_incremental_marking_schedule_test_behind_schedule_returns_delta_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::destroy_incremental_marking_schedule_test_behind_schedule_returns_delta_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::create_test_incremental_marking_schedule_test_behind_schedule_returns_delta_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestEmptyStepDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestEmptyStepDurationTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::destroy_incremental_marking_schedule_test_empty_step_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::destroy_incremental_marking_schedule_test_empty_step_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::create_test_incremental_marking_schedule_test_empty_step_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::destroy_incremental_marking_schedule_test_first_step_returns_default_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::destroy_incremental_marking_schedule_test_first_step_returns_default_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::create_test_incremental_marking_schedule_test_first_step_returns_default_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::destroy_incremental_marking_schedule_test_get_current_step_info_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::destroy_incremental_marking_schedule_test_get_current_step_info_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::create_test_incremental_marking_schedule_test_get_current_step_info_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::destroy_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::create_test_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::destroy_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::destroy_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::create_test_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<SmoothedBytesAndDurationUpdateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<SmoothedBytesAndDurationUpdateTest> {
        destroy: TestFactoryImpl::<SmoothedBytesAndDurationUpdateTest>::destroy_smoothed_bytes_and_duration_update_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<SmoothedBytesAndDurationUpdateTest>::destroy_smoothed_bytes_and_duration_update_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<SmoothedBytesAndDurationUpdateTest>::create_test_smoothed_bytes_and_duration_update_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<SmoothedBytesAndDurationZeroDeltaTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<SmoothedBytesAndDurationZeroDeltaTest> { destroy: TestFactoryImpl::<SmoothedBytesAndDurationZeroDeltaTest>::destroy_smoothed_bytes_and_duration_zero_delta_test, delete: |p0| unsafe {
        TestFactoryImpl::<SmoothedBytesAndDurationZeroDeltaTest>::destroy_smoothed_bytes_and_duration_zero_delta_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<SmoothedBytesAndDurationZeroDeltaTest>::create_test_smoothed_bytes_and_duration_zero_delta_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestClearTest> {
        destroy: TestFactoryImpl::<WorkListTestClearTest>::destroy_work_list_test_clear_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestClearTest>::destroy_work_list_test_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestClearTest>::create_test_work_list_test_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestCreateEmptyTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestCreateEmptyTest> {
        destroy: TestFactoryImpl::<WorkListTestCreateEmptyTest>::destroy_work_list_test_create_empty_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestCreateEmptyTest>::destroy_work_list_test_create_empty_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestCreateEmptyTest>::create_test_work_list_test_create_empty_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WorkListTestFlushToGlobalPopSegmentTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WorkListTestFlushToGlobalPopSegmentTest> { destroy: TestFactoryImpl::<WorkListTestFlushToGlobalPopSegmentTest>::destroy_work_list_test_flush_to_global_pop_segment_test, delete: |p0| unsafe {
        TestFactoryImpl::<WorkListTestFlushToGlobalPopSegmentTest>::destroy_work_list_test_flush_to_global_pop_segment_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WorkListTestFlushToGlobalPopSegmentTest>::create_test_work_list_test_flush_to_global_pop_segment_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WorkListTestFlushToGlobalPushSegmentTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WorkListTestFlushToGlobalPushSegmentTest> { destroy: TestFactoryImpl::<WorkListTestFlushToGlobalPushSegmentTest>::destroy_work_list_test_flush_to_global_push_segment_test, delete: |p0| unsafe {
        TestFactoryImpl::<WorkListTestFlushToGlobalPushSegmentTest>::destroy_work_list_test_flush_to_global_push_segment_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WorkListTestFlushToGlobalPushSegmentTest>::create_test_work_list_test_flush_to_global_push_segment_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestGlobalUpdateNullTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestGlobalUpdateNullTest> {
        destroy: TestFactoryImpl::<WorkListTestGlobalUpdateNullTest>::destroy_work_list_test_global_update_null_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestGlobalUpdateNullTest>::destroy_work_list_test_global_update_null_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<WorkListTestGlobalUpdateNullTest>::create_test_work_list_test_global_update_null_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestGlobalUpdateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestGlobalUpdateTest> {
        destroy: TestFactoryImpl::<WorkListTestGlobalUpdateTest>::destroy_work_list_test_global_update_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestGlobalUpdateTest>::destroy_work_list_test_global_update_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestGlobalUpdateTest>::create_test_work_list_test_global_update_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestLocalClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestLocalClearTest> {
        destroy: TestFactoryImpl::<WorkListTestLocalClearTest>::destroy_work_list_test_local_clear_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestLocalClearTest>::destroy_work_list_test_local_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestLocalClearTest>::create_test_work_list_test_local_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestLocalPushPopTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestLocalPushPopTest> {
        destroy: TestFactoryImpl::<WorkListTestLocalPushPopTest>::destroy_work_list_test_local_push_pop_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestLocalPushPopTest>::destroy_work_list_test_local_push_pop_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestLocalPushPopTest>::create_test_work_list_test_local_push_pop_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WorkListTestLocalPushStaysPrivateTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WorkListTestLocalPushStaysPrivateTest> { destroy: TestFactoryImpl::<WorkListTestLocalPushStaysPrivateTest>::destroy_work_list_test_local_push_stays_private_test, delete: |p0| unsafe {
        TestFactoryImpl::<WorkListTestLocalPushStaysPrivateTest>::destroy_work_list_test_local_push_stays_private_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WorkListTestLocalPushStaysPrivateTest>::create_test_work_list_test_local_push_stays_private_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestMergeGlobalPoolTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestMergeGlobalPoolTest> {
        destroy: TestFactoryImpl::<WorkListTestMergeGlobalPoolTest>::destroy_work_list_test_merge_global_pool_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestMergeGlobalPoolTest>::destroy_work_list_test_merge_global_pool_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<WorkListTestMergeGlobalPoolTest>::create_test_work_list_test_merge_global_pool_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WorkListTestMultipleSegmentsStolenTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WorkListTestMultipleSegmentsStolenTest> { destroy: TestFactoryImpl::<WorkListTestMultipleSegmentsStolenTest>::destroy_work_list_test_multiple_segments_stolen_test, delete: |p0| unsafe {
        TestFactoryImpl::<WorkListTestMultipleSegmentsStolenTest>::destroy_work_list_test_multiple_segments_stolen_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WorkListTestMultipleSegmentsStolenTest>::create_test_work_list_test_multiple_segments_stolen_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentClearTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentClearTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentClearTest>::destroy_work_list_test_segment_clear_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentClearTest>::destroy_work_list_test_segment_clear_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestSegmentClearTest>::create_test_work_list_test_segment_clear_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentCreateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentCreateTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentCreateTest>::destroy_work_list_test_segment_create_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentCreateTest>::destroy_work_list_test_segment_create_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestSegmentCreateTest>::create_test_work_list_test_segment_create_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentIsEmptyTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentIsEmptyTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentIsEmptyTest>::destroy_work_list_test_segment_is_empty_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentIsEmptyTest>::destroy_work_list_test_segment_is_empty_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<WorkListTestSegmentIsEmptyTest>::create_test_work_list_test_segment_is_empty_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentIsFullTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentIsFullTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentIsFullTest>::destroy_work_list_test_segment_is_full_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentIsFullTest>::destroy_work_list_test_segment_is_full_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestSegmentIsFullTest>::create_test_work_list_test_segment_is_full_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentPushPopTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentPushPopTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentPushPopTest>::destroy_work_list_test_segment_push_pop_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentPushPopTest>::destroy_work_list_test_segment_push_pop_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<WorkListTestSegmentPushPopTest>::create_test_work_list_test_segment_push_pop_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentPushTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentPushTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentPushTest>::destroy_work_list_test_segment_push_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentPushTest>::destroy_work_list_test_segment_push_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestSegmentPushTest>::create_test_work_list_test_segment_push_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentUpdateFalseTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentUpdateFalseTest> {
        destroy:
            TestFactoryImpl::<WorkListTestSegmentUpdateFalseTest>::destroy_work_list_test_segment_update_false_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentUpdateFalseTest>::destroy_work_list_test_segment_update_false_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<WorkListTestSegmentUpdateFalseTest>::create_test_work_list_test_segment_update_false_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSegmentUpdateTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSegmentUpdateTest> {
        destroy: TestFactoryImpl::<WorkListTestSegmentUpdateTest>::destroy_work_list_test_segment_update_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSegmentUpdateTest>::destroy_work_list_test_segment_update_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WorkListTestSegmentUpdateTest>::create_test_work_list_test_segment_update_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WorkListTestSingleSegmentStealTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WorkListTestSingleSegmentStealTest> {
        destroy:
            TestFactoryImpl::<WorkListTestSingleSegmentStealTest>::destroy_work_list_test_single_segment_steal_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTestSingleSegmentStealTest>::destroy_work_list_test_single_segment_steal_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test:
            TestFactoryImpl::<WorkListTestSingleSegmentStealTest>::create_test_work_list_test_single_segment_steal_test,
        _of: std::marker::PhantomData,
    },
},));

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableAppendString8EntryToMapTestAppendThreeEntriesTest =
    TestFactoryImplVtable<AppendString8EntryToMapTestAppendThreeEntriesTest<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableConvertJSONToCBORTestRoundTripValidJson16Test =
    TestFactoryImplVtable<ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type TestFactoryImplVtableConvertJSONToCBORTestRoundTripValidJsonTest =
    TestFactoryImplVtable<ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLocation {
    pub file: string,
    pub line: i32,
}

impl CodeLocation {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { file: string::new_copy(&raw const (*other).file), line: (*other).line }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { file: string::new_move(&raw mut (*other).file), line: (*other).line }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).file); }

    #[inline]
    pub unsafe fn new(a_file: *mut string, a_line: i32) -> Self {
        Self { file: string::new_move(a_file), line: a_line }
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
pub type SuiteApiResolverSharedHeapEmptyTestPlatform = SuiteApiResolver<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverU8AppendString8EntryToMapTestAppendThreeEntriesTest =
    SuiteApiResolver<AppendString8EntryToMapTestAppendThreeEntriesTest<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverU8ConvertJSONToCBORTestRoundTripValidJson16Test =
    SuiteApiResolver<ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type SuiteApiResolverU8ConvertJSONToCBORTestRoundTripValidJsonTest =
    SuiteApiResolver<ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>>>;

impl<T: Copy> SuiteApiResolver<T> {
    #[inline]
    pub unsafe fn get_set_up_case_or_suite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::set_up_test_case), Some(Test::set_up_test_case));
        let test_suite_fp = get_not_default_or_null(Some(Test::set_up_test_suite), Some(Test::set_up_test_suite));
        if !is_true(test_case_fp.is_none() || test_suite_fp.is_none()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    512,
                );
                ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both SetUpTestSuite and SetUpTestCase, please make sure there is only one present at ".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if test_case_fp.is_some() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_set_up_case_or_suite_str(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::set_up_test_case), Some(Test::set_up_test_case));
        let test_suite_fp =
            get_not_default_or_null(Some(TestWithPlatform::set_up_test_suite), Some(Test::set_up_test_suite));
        if !is_true(test_case_fp.is_none() || test_suite_fp.is_none()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    512,
                );
                ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both SetUpTestSuite and SetUpTestCase, please make sure there is only one present at ".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if test_case_fp.is_some() { test_case_fp } else { test_suite_fp }
    }

    #[inline]
    pub unsafe fn get_tear_down_case_or_suite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::tear_down_test_case), Some(Test::tear_down_test_case));
        let test_suite_fp = get_not_default_or_null(Some(Test::tear_down_test_suite), Some(Test::tear_down_test_suite));
        if !is_true(test_case_fp.is_none() || test_suite_fp.is_none()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    533,
                );
                ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both TearDownTestSuite and TearDownTestCase, please make sure there is only one present at".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if test_case_fp.is_some() { test_case_fp } else { test_suite_fp }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_tear_down_case_or_suite_str(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
        let test_case_fp = get_not_default_or_null(Some(Test::tear_down_test_case), Some(Test::tear_down_test_case));
        let test_suite_fp =
            get_not_default_or_null(Some(TestWithPlatform::tear_down_test_suite), Some(Test::tear_down_test_suite));
        if !is_true(test_case_fp.is_none() || test_suite_fp.is_none()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h".as_ptr(),
                    533,
                );
                ostream::shl_i32(print_str(print_str(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition !test_case_fp || !test_suite_fp failed. ".as_ptr()), c"Test can not provide both TearDownTestSuite and TearDownTestCase, please make sure there is only one present at".as_ptr()), filename), c":".as_ptr()), line_num);
            }
        }
        if test_case_fp.is_some() { test_case_fp } else { test_suite_fp }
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
    pub unsafe fn test_exists(self, test_name: *const string) -> bool { !self.find_test(test_name).is_null() }

    #[inline]
    pub unsafe fn find_test(self, test_name: *const string) -> *const RegisteredTest {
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
pub unsafe fn get_prefix_until_comma(ret: *mut string, str_: *const i8) {
    let comma = strchr_str(str_, b',' as i32);
    *ret = if comma.is_null() {
        string::with_s(str_, rt::zeroed!(allocator<i8>))
    } else {
        string::with_first_str(str_, comma, rt::zeroed!(allocator<i8>))
    };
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
    pub unsafe fn get_name(ret: *mut string, i: i32) { streamable_to_string::<i32>(ret, &raw const i); }
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_2<T: Copy>(
    p1: Types0<T>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_2<T: Copy, U: Copy>(
    p1: Types<T, U>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_2::<U>(rt::zeroed::<Types0<U>>(), result, i.wrapping_add(1));
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    p1: Types5<T, U, V, W, X, Y>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_13::<U, V, W, X, Y>(
        rt::zeroed::<Types4<U, V, W, X, Y>>(),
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
    p1: Types15<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_14::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types14<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_5<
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
    p1: Types13<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_15::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types12<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_6<T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: Types3<T, U, V, W>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types::<U, V, W>(rt::zeroed::<Types2<U, V, W>>(), result, i.wrapping_add(1));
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
    T2_4: Copy,
    T2_5: Copy,
>(
    p1: Types11<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_16::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
        rt::zeroed::<Types10<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>>(),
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
    T2_2: Copy,
    T2_3: Copy,
>(
    p1: Types9<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_10::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(
        rt::zeroed::<Types8<U, V, W, X, Y, Z, T2, T2_2, T2_3>>(),
        result,
        i.wrapping_add(1),
    );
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
>(
    p1: Types7<T, U, V, W, X, Y, Z, T2>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_12::<U, V, W, X, Y, Z, T2>(
        rt::zeroed::<Types6<U, V, W, X, Y, Z, T2>>(),
        result,
        i.wrapping_add(1),
    );
}

pub unsafe fn generate_names_recursively<Types: Copy, T: Copy>(
    p1: Types,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) where
    T: GenerateNamesRecursively,
{
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    <T as GenerateNamesRecursively>::generate_names_recursively(rt::zeroed::<T>(), result, i.wrapping_add(1));
}

pub trait GenerateNamesRecursively: Sized {
    unsafe fn generate_names_recursively(p1: Self, result: *mut vector<string, allocator<string>>, i: i32);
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
>(
    p1: Types8<T, U, V, W, X, Y, Z, T2, T2_2>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_9::<U, V, W, X, Y, Z, T2, T2_2>(
        rt::zeroed::<Types7<U, V, W, X, Y, Z, T2, T2_2>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_11<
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
    p1: Types16<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_4::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types15<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_12<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    p1: Types6<T, U, V, W, X, Y, Z>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_3::<U, V, W, X, Y, Z>(
        rt::zeroed::<Types5<U, V, W, X, Y, Z>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_13<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    p1: Types4<T, U, V, W, X>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_6::<U, V, W, X>(rt::zeroed::<Types3<U, V, W, X>>(), result, i.wrapping_add(1));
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
    p1: Types14<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_5::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types13<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types_15<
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
    p1: Types12<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_7::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>(
        rt::zeroed::<Types11<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>>(),
        result,
        i.wrapping_add(1),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names_recursively_types<T: Copy, U: Copy, V: Copy>(
    p1: Types2<T, U, V>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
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
    p1: Types10<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    result: *mut vector<string, allocator<string>>,
    i: i32,
) {
    {
        rt::temp!(t, string);
        DefaultNameGenerator::get_name(t.p(), i);
        vector::<string, allocator<string>>::push_back(result, t.live());
    }
    generate_names_recursively_types_8::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
        rt::zeroed::<Types9<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>(),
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
> GenerateNamesRecursively for Types17<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>
{
    #[inline(always)]
    unsafe fn generate_names_recursively(p1: Self, result: *mut vector<string, allocator<string>>, i: i32) {
        generate_names_recursively::<
            Types17<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
            Types16<U, V, W, X, Y, Z, T2, T2_2, T2_3, T, T2_4, T2_5>,
        >(p1, result, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypesU32I64F32 as GenerateNamesRecursively: generate_names_recursively(p1: Self, result: *mut vector<string, allocator<string>>, i: i32) = generate_names_recursively::<TypesU32I64F32, TypesIsizeI64F32>);
#[cfg(feature = "unittests")]
rt::forward!(TypesIsizeI64F32 as GenerateNamesRecursively: generate_names_recursively(p1: Self, result: *mut vector<string, allocator<string>>, i: i32) = generate_names_recursively::<TypesIsizeI64F32, TypesUsizeI64F32>);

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
> GenerateNamesRecursively for Types16<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>
{
    #[inline(always)]
    unsafe fn generate_names_recursively(p1: Self, result: *mut vector<string, allocator<string>>, i: i32) {
        generate_names_recursively_types_11::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(p1, result, i)
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn generate_names<T: Copy, U: Copy>(ret: *mut vector<string, allocator<string>>) {
    *ret = vector::<string, allocator<string>>::new();
    let _result = rt::guard(ret);
    generate_names_recursively_2::<T, U>(rt::zeroed::<Types<T, U>>(), ret, 0);
    core::mem::forget(_result);
}

pub unsafe fn generate_names_i8<Types: Copy, T: Copy>(ret: *mut vector<string, allocator<string>>)
where
    T: GenerateNamesRecursively,
{
    *ret = vector::<string, allocator<string>>::new();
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
pub type TypeParameterizedTestIsize = TypeParameterizedTest<Types3<isize, usize, f32, f64>>;

#[cfg(feature = "unittests")]
pub type TypeParameterizedTestI32 = TypeParameterizedTest<Types3<i32, u32, isize, usize>>;

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<Large>> {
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_13,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_large(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite_str(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite_str(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_13>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<GtestTypeParamsMinorGCTestForType> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_16,
        TestFactoryImpl<U>: New_13,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_small(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite_str(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite_str(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_16>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<Large>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<f64>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_f64(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_f64(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_6>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types<f32, f64>> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_8,
        TestFactoryImpl<U>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_f32(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_f32(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_8>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<f64>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

impl<Types: Copy> TypeParameterizedTest<Types> {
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_4,
        TestFactoryImpl<V>: New_3,
        TestFactoryImpl<X>: New_2,
        TestFactoryImpl<Z>: New,
        TypeParameterizedTest<T2>: Register<T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_i32(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i32_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_4>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
            T2_10,
            T2_11,
            T2_12,
            T2_13,
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_2,
        TestFactoryImpl<V>: New,
        TypeParameterizedTest<W>: Register<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_isize(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_isize_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_2>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<U>::register_str_8::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_7,
        TestFactoryImpl<V>: New_5,
        TestFactoryImpl<X>: New_4,
        TestFactoryImpl<Z>: New_3,
        TestFactoryImpl<T2_2>: New_2,
        TestFactoryImpl<T2_4>: New,
        TypeParameterizedTest<T2_5>:
            Register<T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_i16(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i16_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_7>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
            T2_12,
            T2_13,
            T2_14,
            T2_15,
            T2_16,
            T2_17,
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_11,
        TestFactoryImpl<V>: New_9,
        TestFactoryImpl<X>: New_7,
        TestFactoryImpl<Z>: New_5,
        TestFactoryImpl<T2_2>: New_4,
        TestFactoryImpl<T2_4>: New_3,
        TestFactoryImpl<T2_6>: New_2,
        TestFactoryImpl<T2_8>: New,
        TypeParameterizedTest<T2_9>:
            Register<T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17, T2_18, T2_19, T2_20, T2_21>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    gtest_support::get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i8_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_11>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
            T2_14,
            T2_15,
            T2_16,
            T2_17,
            T2_18,
            T2_19,
            T2_20,
            T2_21,
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_9,
        TestFactoryImpl<V>: New_7,
        TestFactoryImpl<X>: New_5,
        TestFactoryImpl<Z>: New_4,
        TestFactoryImpl<T2_2>: New_3,
        TestFactoryImpl<T2_4>: New_2,
        TestFactoryImpl<T2_6>: New,
        TypeParameterizedTest<T2_7>:
            Register<T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17, T2_18, T2_19>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u8(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u8_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_9>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_3,
        TestFactoryImpl<V>: New_2,
        TestFactoryImpl<X>: New,
        TypeParameterizedTest<Y>: Register<Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u32(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u32_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_3>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New,
        TypeParameterizedTest<U>: Register<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_usize(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_usize_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        <TypeParameterizedTest<U> as Register<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>>::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_5,
        TestFactoryImpl<V>: New_4,
        TestFactoryImpl<X>: New_3,
        TestFactoryImpl<Z>: New_2,
        TestFactoryImpl<T2_2>: New,
        TypeParameterizedTest<T2_3>:
            Register<T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u16(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u16_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_5>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
            T2_12,
            T2_13,
            T2_14,
            T2_15,
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_15,
        TestFactoryImpl<V>: New_12,
        TestFactoryImpl<X>: New_10,
        TypeParameterizedTest<Y>: Register_2<Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_i32(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i32_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_15>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<U>::register_str_14::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_10,
        TypeParameterizedTest<U>: Register_2<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_isize(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_isize_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_10>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        <TypeParameterizedTest<U> as Register_2<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>>::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
    >(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_19,
        TestFactoryImpl<V>: New_18,
        TestFactoryImpl<X>: New_15,
        TestFactoryImpl<Z>: New_12,
        TestFactoryImpl<T2_2>: New_10,
        TypeParameterizedTest<T2_3>: Register_2<T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_i16(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i16_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_19>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }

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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_22,
        TestFactoryImpl<V>: New_21,
        TestFactoryImpl<X>: New_19,
        TestFactoryImpl<Z>: New_18,
        TestFactoryImpl<T2_2>: New_15,
        TestFactoryImpl<T2_4>: New_12,
        TestFactoryImpl<T2_6>: New_10,
        TypeParameterizedTest<T2_7>: Register_2<T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15, T2_16, T2_17>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    gtest_support::get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i8_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_22>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_21,
        TestFactoryImpl<V>: New_19,
        TestFactoryImpl<X>: New_18,
        TestFactoryImpl<Z>: New_15,
        TestFactoryImpl<T2_2>: New_12,
        TestFactoryImpl<T2_4>: New_10,
        TypeParameterizedTest<T2_5>: Register_2<T2_6, T2_7, T2_8, T2_9, T2_10, T2_11, T2_12, T2_13, T2_14, T2_15>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u8(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u8_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_21>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<U>::register_str_12::<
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_12,
        TestFactoryImpl<V>: New_10,
        TypeParameterizedTest<W>: Register_2<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u32(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u32_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_12>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<U>::register_str_11::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_18,
        TestFactoryImpl<V>: New_15,
        TestFactoryImpl<X>: New_12,
        TestFactoryImpl<Z>: New_10,
        TypeParameterizedTest<T2>: Register_2<T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9, T2_10, T2_11>,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u16(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u16_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_18>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<U>::register_str_10::<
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesU16F32> {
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_17,
        TestFactoryImpl<U>: New_14,
        TestFactoryImpl<V>: New_11,
        TestFactoryImpl<W>: New_9,
        TestFactoryImpl<X>: New_7,
        TestFactoryImpl<Y>: New_5,
        TestFactoryImpl<Z>: New_4,
        TestFactoryImpl<T2>: New_3,
        TestFactoryImpl<T2_2>: New_2,
        TestFactoryImpl<T2_3>: New,
        TestFactoryImpl<T2_4>: New_8,
        TestFactoryImpl<T2_5>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_i64(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i64_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_17>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<TypesI32F32>::register_str::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI32F32> {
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_14,
        TestFactoryImpl<U>: New_11,
        TestFactoryImpl<V>: New_9,
        TestFactoryImpl<W>: New_7,
        TestFactoryImpl<X>: New_5,
        TestFactoryImpl<Y>: New_4,
        TestFactoryImpl<Z>: New_3,
        TestFactoryImpl<T2>: New_2,
        TestFactoryImpl<T2_2>: New,
        TestFactoryImpl<T2_3>: New_8,
        TestFactoryImpl<T2_4>: New_6,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u64(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u64_hashing_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_14>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<TypesU32F32>::register::<
            U,
            TypesIsizeF32,
            V,
            TypesUsizeF32,
            W,
            TypesF32,
            X,
            TypesF64,
            Y,
            TypesU32_2,
            Z,
            Types3<isize, usize, f32, f64>,
            T2,
            Types2<usize, f32, f64>,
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types<Float32Type, Float64Type>> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_33,
        TestFactoryImpl<U>: New_28,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_float32_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_33>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<Float64Type>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<Float64Type>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_28,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_float64_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_28>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types<Word32Type, Word64Type>> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_34,
        TestFactoryImpl<U>: New_29,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_word32_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_34>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<Word64Type>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<Word64Type>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_29,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_word64_type(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_29>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<GroupPortableImpl>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_23,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_group_portable_impl(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_23>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy, V: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_30,
        TestFactoryImpl<U>: New_25,
        TestFactoryImpl<V>: New_23,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_group_sse2_impl(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_30>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types<GroupSse2Polyfill, GroupPortableImpl>>::register_str::<U, V>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types<GroupSse2Polyfill, GroupPortableImpl>> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_25,
        TestFactoryImpl<U>: New_23,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_group_sse2_polyfill(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_25>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<GroupPortableImpl>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesU16> {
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_26,
        TestFactoryImpl<U>: New_24,
        TestFactoryImpl<V>: New_22,
        TestFactoryImpl<W>: New_21,
        TestFactoryImpl<X>: New_19,
        TestFactoryImpl<Y>: New_18,
        TestFactoryImpl<Z>: New_15,
        TestFactoryImpl<T2>: New_12,
        TestFactoryImpl<T2_2>: New_10,
        TestFactoryImpl<T2_3>: New_20,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_i64(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_i64_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_26>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<TypesI32>::register_str::<U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI32> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_24,
        TestFactoryImpl<U>: New_22,
        TestFactoryImpl<V>: New_21,
        TestFactoryImpl<W>: New_19,
        TestFactoryImpl<X>: New_18,
        TestFactoryImpl<Y>: New_15,
        TestFactoryImpl<Z>: New_12,
        TestFactoryImpl<T2>: New_10,
        TestFactoryImpl<T2_2>: New_20,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u64(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u64_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_24>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<TypesU32>::register_str_2::<
            U,
            TypesIsize,
            V,
            TypesUsize,
            W,
            TypesU16_2,
            X,
            Types3<i32, u32, isize, usize>,
            Y,
            Types2<u32, isize, usize>,
            Z,
            Types<isize, usize>,
            T2,
            Types0<usize>,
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
        >(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI16> {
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
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_20,
        TestFactoryImpl<U>: New_26,
        TestFactoryImpl<V>: New_24,
        TestFactoryImpl<W>: New_22,
        TestFactoryImpl<X>: New_21,
        TestFactoryImpl<Y>: New_19,
        TestFactoryImpl<Z>: New_18,
        TestFactoryImpl<T2>: New_15,
        TestFactoryImpl<T2_2>: New_12,
        TestFactoryImpl<T2_3>: New_10,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_usize(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_usize_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_20>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<TypesU16>::register_str::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<usize>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_20,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_usize(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_usize_utils_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_20>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types<u8, u16>> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_31,
        TestFactoryImpl<U>: New_27,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u8(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u8_span_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_31>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<u16>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<u16>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_27,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name_u16(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u16_span_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_27>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<Types0<string>> {
    #[inline]
    pub unsafe fn register_str<T: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_32,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_string_convert_json_to_cbor_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_32>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTestNone::register(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
        )
    }
}

#[cfg(feature = "unittests")]
impl TypeParameterizedTest<TypesI8CharTraits> {
    #[inline]
    pub unsafe fn register_str<T: Copy, U: Copy>(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool
    where
        TestFactoryImpl<T>: New_35,
        TestFactoryImpl<U>: New_32,
    {
        // First, registers the first type-parameterized test in the type
        // list.
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_8, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_7, string);
            rt::temp!(t_9, CodeLocation);
            add_copy(
                t_8.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(prefix, rt::zeroed!(allocator<i8>));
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
                vector::<string, allocator<string>>::index(type_names, index as usize),
            );
            make_and_register_test_info(
                t_8.live(),
                string::c_str({
                    strip_trailing_spaces(t_5.p(), {
                        get_prefix_until_comma(t_6.p(), test_names);
                        t_6.live()
                    });
                    t_5.live()
                }),
                string::c_str({
                    get_type_name(t_7.p());
                    t_7.live()
                }),
                /* No value parameter. */ std::ptr::null::<i8>(),
                {
                    *t_9.p() = CodeLocation::new_copy(code_location);
                    t_9.live()
                },
                get_type_id_u8_convert_json_to_cbor_test(),
                SuiteApiResolver::<T>::get_set_up_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                SuiteApiResolver::<T>::get_tear_down_case_or_suite(
                    string::c_str(&raw const (*code_location).file),
                    (*code_location).line,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<TestFactoryImpl<T>>()) as *mut TestFactoryImpl<T>,
                    <TestFactoryImpl<T> as New_35>::new(),
                ) as *mut TestFactoryBase,
            );
        }
        // Next, recurses (at compile time) with the tail of the type list.
        TypeParameterizedTest::<Types0<string>>::register_str::<U>(
            prefix,
            &mut rt::scoped(CodeLocation::new_move(code_location)).0,
            case_name,
            test_names,
            index.wrapping_add(1),
            type_names,
        )
    }
}

pub trait New_13: Sized {
    unsafe fn new() -> Self;
}

pub trait New_16: Sized {
    unsafe fn new() -> Self;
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

pub trait New_33: Sized {
    unsafe fn new() -> Self;
}

pub trait New_28: Sized {
    unsafe fn new() -> Self;
}

pub trait New_34: Sized {
    unsafe fn new() -> Self;
}

pub trait New_29: Sized {
    unsafe fn new() -> Self;
}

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

pub trait New_31: Sized {
    unsafe fn new() -> Self;
}

pub trait New_27: Sized {
    unsafe fn new() -> Self;
}

pub trait New_32: Sized {
    unsafe fn new() -> Self;
}

pub trait New_35: Sized {
    unsafe fn new() -> Self;
}

pub trait Register<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>: Sized {
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool;
}

pub trait Register_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Register<T, U, (), (), (), (), (), (), (), (), (), ()> for TypeParameterizedTest<Types<f32, f64>>
where
    TestFactoryImpl<T>: New_8,
    TestFactoryImpl<U>: New_6,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool {
        TypeParameterizedTest::<Types<f32, f64>>::register_str::<T, U>(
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
> Register<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5> for TypeParameterizedTest<TypesU16F32>
where
    TestFactoryImpl<T>: New_17,
    TestFactoryImpl<U>: New_14,
    TestFactoryImpl<V>: New_11,
    TestFactoryImpl<W>: New_9,
    TestFactoryImpl<X>: New_7,
    TestFactoryImpl<Y>: New_5,
    TestFactoryImpl<Z>: New_4,
    TestFactoryImpl<T2>: New_3,
    TestFactoryImpl<T2_2>: New_2,
    TestFactoryImpl<T2_3>: New,
    TestFactoryImpl<T2_4>: New_8,
    TestFactoryImpl<T2_5>: New_6,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool {
        TypeParameterizedTest::<TypesU16F32>::register_str::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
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
    Register_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for TypeParameterizedTest<TypesI16>
where
    TestFactoryImpl<T>: New_20,
    TestFactoryImpl<U>: New_26,
    TestFactoryImpl<V>: New_24,
    TestFactoryImpl<W>: New_22,
    TestFactoryImpl<X>: New_21,
    TestFactoryImpl<Y>: New_19,
    TestFactoryImpl<Z>: New_18,
    TestFactoryImpl<T2>: New_15,
    TestFactoryImpl<T2_2>: New_12,
    TestFactoryImpl<T2_3>: New_10,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool {
        TypeParameterizedTest::<TypesI16>::register_str::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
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
impl<T: Copy> Register_2<T, (), (), (), (), (), (), (), (), ()> for TypeParameterizedTest<Types0<usize>>
where
    TestFactoryImpl<T>: New_20,
{
    #[inline(always)]
    unsafe fn register(
        prefix: *const i8,
        code_location: *mut CodeLocation,
        case_name: *const i8,
        test_names: *const i8,
        index: i32,
        type_names: *const vector<string, allocator<string>>,
    ) -> bool {
        TypeParameterizedTest::<Types0<usize>>::register_str::<T>(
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

pub type FlatTupleElemBase0I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 0, i32>;

pub type FlatTupleElemBase1I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 1, i32>;

pub type FlatTupleElemBase2I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 2, i32>;

pub type FlatTupleElemBase3I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 3, i32>;

pub type FlatTupleElemBase4I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 4, i32>;

pub type FlatTupleElemBase5I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 5, i32>;

pub type FlatTupleElemBase6I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 6, i32>;

pub type FlatTupleElemBase7I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 7, i32>;

pub type FlatTupleElemBase8I32 = FlatTupleElemBase<FlatTuple9<i32, i32>, 8, i32>;

pub type FlatTupleElemBase0MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 0, MachineType>;

pub type FlatTupleElemBase10MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 10, MachineType>;

pub type FlatTupleElemBase1MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 1, MachineType>;

pub type FlatTupleElemBase2MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 2, MachineType>;

pub type FlatTupleElemBase3MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 3, MachineType>;

pub type FlatTupleElemBase4MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 4, MachineType>;

pub type FlatTupleElemBase5MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 5, MachineType>;

pub type FlatTupleElemBase6MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 6, MachineType>;

pub type FlatTupleElemBase7MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 7, MachineType>;

pub type FlatTupleElemBase8MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 8, MachineType>;

pub type FlatTupleElemBase9MachineType = FlatTupleElemBase<FlatTuple11<MachineType, MachineType>, 9, MachineType>;

pub type FlatTupleElemBase0IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 0, IndependentValueType>;

pub type FlatTupleElemBase10IndependentValueType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 10, IndependentHeapType>;

pub type FlatTupleElemBase1IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 1, IndependentValueType>;

pub type FlatTupleElemBase2IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 2, IndependentValueType>;

pub type FlatTupleElemBase3IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 3, IndependentValueType>;

pub type FlatTupleElemBase4IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 4, IndependentValueType>;

pub type FlatTupleElemBase5IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 5, IndependentHeapType>;

pub type FlatTupleElemBase6IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 6, IndependentHeapType>;

pub type FlatTupleElemBase7IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 7, IndependentHeapType>;

pub type FlatTupleElemBase8IndependentValueTypeIndependentHeapType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 8, IndependentHeapType>;

pub type FlatTupleElemBase9IndependentValueType =
    FlatTupleElemBase<FlatTuple11<IndependentValueType, IndependentHeapType>, 9, IndependentHeapType>;

pub type FlatTupleElemBase0IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 0, IndependentValueType>;

pub type FlatTupleElemBase1IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 1, IndependentValueType>;

pub type FlatTupleElemBase2IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 2, IndependentValueType>;

pub type FlatTupleElemBase3IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 3, IndependentValueType>;

pub type FlatTupleElemBase4IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 4, IndependentValueType>;

pub type FlatTupleElemBase5IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 5, IndependentHeapType>;

pub type FlatTupleElemBase6IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 6, IndependentHeapType>;

pub type FlatTupleElemBase7IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 7, IndependentHeapType>;

pub type FlatTupleElemBase8IndependentValueType =
    FlatTupleElemBase<FlatTuple9<IndependentValueType, IndependentHeapType>, 8, IndependentHeapType>;

impl<Derived: Copy, const I: usize, Arg: Copy> FlatTupleElemBase<Derived, I, Arg> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, t: Arg) -> Self { Self { value: t, _of: std::marker::PhantomData } }
}

#[cfg(feature = "unittests")]
impl<const I: usize> FlatTupleElemBase<FlatTuple4<FlagAndName>, I, FlagAndName> {
    #[inline]
    pub unsafe fn new_flag_and_name(p1: FlatTupleConstructTag, t: *mut FlagAndName) -> Self {
        Self { value: *t, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase_2<T> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple<T>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple<T>, 1, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBaseUsize<T, U = IndependentHeapType> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple9<T, U>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple9<T, U>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple9<T, U>, 2, T>,
    pub base_flat_tuple_elem_base___: FlatTupleElemBase<FlatTuple9<T, U>, 3, T>,
    pub base_flat_tuple_elem_base____: FlatTupleElemBase<FlatTuple9<T, U>, 4, T>,
    pub base_flat_tuple_elem_base_____: FlatTupleElemBase<FlatTuple9<T, U>, 5, U>,
    pub base_flat_tuple_elem_base______: FlatTupleElemBase<FlatTuple9<T, U>, 6, U>,
    pub base_flat_tuple_elem_base_______: FlatTupleElemBase<FlatTuple9<T, U>, 7, U>,
    pub base_flat_tuple_elem_base________: FlatTupleElemBase<FlatTuple9<T, U>, 8, U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase3<T> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple3<T>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple3<T>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple3<T>, 2, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBaseUsize_2<T> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple4<T>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple4<T>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple4<T>, 2, T>,
    pub base_flat_tuple_elem_base___: FlatTupleElemBase<FlatTuple4<T>, 3, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTupleBase<T, U = IndependentHeapType> {
    pub base_flat_tuple_elem_base: FlatTupleElemBase<FlatTuple11<T, U>, 0, T>,
    pub base_flat_tuple_elem_base_: FlatTupleElemBase<FlatTuple11<T, U>, 1, T>,
    pub base_flat_tuple_elem_base__: FlatTupleElemBase<FlatTuple11<T, U>, 2, T>,
    pub base_flat_tuple_elem_base___: FlatTupleElemBase<FlatTuple11<T, U>, 3, T>,
    pub base_flat_tuple_elem_base____: FlatTupleElemBase<FlatTuple11<T, U>, 4, T>,
    pub base_flat_tuple_elem_base_____: FlatTupleElemBase<FlatTuple11<T, U>, 5, U>,
    pub base_flat_tuple_elem_base______: FlatTupleElemBase<FlatTuple11<T, U>, 6, U>,
    pub base_flat_tuple_elem_base_______: FlatTupleElemBase<FlatTuple11<T, U>, 7, U>,
    pub base_flat_tuple_elem_base________: FlatTupleElemBase<FlatTuple11<T, U>, 8, U>,
    pub base_flat_tuple_elem_base_________: FlatTupleElemBase<FlatTuple11<T, U>, 9, U>,
    pub base_flat_tuple_elem_base__________: FlatTupleElemBase<FlatTuple11<T, U>, 10, U>,
}

impl<Args0: Copy> FlatTupleBase_2<Args0> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, args: Args0, args_2: Args0) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple<Args0>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple<Args0>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_2,
            ),
        }
    }
}

impl<Args0: Copy, Args5: Copy> FlatTupleBaseUsize<Args0, Args5> {
    #[inline]
    pub unsafe fn new(
        p1: FlatTupleConstructTag,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Args0,
        args_6: Args5,
        args_7: Args5,
        args_8: Args5,
        args_9: Args5,
    ) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_2,
            ),
            base_flat_tuple_elem_base__: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 2, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
            base_flat_tuple_elem_base___: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 3, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_4,
            ),
            base_flat_tuple_elem_base____: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 4, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_5,
            ),
            base_flat_tuple_elem_base_____: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 5, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_6,
            ),
            base_flat_tuple_elem_base______: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 6, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_7,
            ),
            base_flat_tuple_elem_base_______: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 7, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_8,
            ),
            base_flat_tuple_elem_base________: FlatTupleElemBase::<FlatTuple9<Args0, Args5>, 8, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_9,
            ),
        }
    }
}

impl<Args0: Copy> FlatTupleBase3<Args0> {
    #[inline]
    pub unsafe fn new(p1: FlatTupleConstructTag, args: Args0, args_2: Args0, args_3: Args0) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple3<Args0>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple3<Args0>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_2,
            ),
            base_flat_tuple_elem_base__: FlatTupleElemBase::<FlatTuple3<Args0>, 2, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
        }
    }
}

impl<Args0: Copy, Args5: Copy> FlatTupleBase<Args0, Args5> {
    #[inline]
    pub unsafe fn new(
        p1: FlatTupleConstructTag,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Args0,
        args_6: Args5,
        args_7: Args5,
        args_8: Args5,
        args_9: Args5,
        args_10: Args5,
        args_11: Args5,
    ) -> Self {
        Self {
            base_flat_tuple_elem_base: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 0, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args,
            ),
            base_flat_tuple_elem_base_: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 1, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_2,
            ),
            base_flat_tuple_elem_base__: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 2, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_3,
            ),
            base_flat_tuple_elem_base___: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 3, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_4,
            ),
            base_flat_tuple_elem_base____: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 4, Args0>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_5,
            ),
            base_flat_tuple_elem_base_____: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 5, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_6,
            ),
            base_flat_tuple_elem_base______: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 6, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_7,
            ),
            base_flat_tuple_elem_base_______: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 7, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_8,
            ),
            base_flat_tuple_elem_base________: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 8, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_9,
            ),
            base_flat_tuple_elem_base_________: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 9, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_10,
            ),
            base_flat_tuple_elem_base__________: FlatTupleElemBase::<FlatTuple11<Args0, Args5>, 10, Args5>::new(
                FlatTupleConstructTag { _empty: 0 },
                args_11,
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

impl<T: Copy> FlatTupleBase3<T> {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base.value }

    #[inline]
    pub unsafe fn get_1(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base_.value }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const T { &raw const (*this).base_flat_tuple_elem_base__.value }
}

impl<T: Copy> FlatTupleBaseUsize_2<T> {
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

#[cfg(feature = "unittests")]
rt::forward!(FlatTupleBaseUsize_2<FlagAndName> as NewWithFlatTupleConstructTag<*mut FlagAndName>: new(p1: FlatTupleConstructTag, args: *mut FlagAndName, args_2: *mut FlagAndName, args_3: *mut FlagAndName, args_4: *mut FlagAndName) -> Self = FlatTupleBaseUsize_2::<FlagAndName>::new);
#[cfg(feature = "unittests")]
rt::forward!(FlatTupleBaseUsize_2<MicrotaskQueueTestConfig> as NewWithFlatTupleConstructTag<MicrotaskQueueTestConfig>: new(p1: FlatTupleConstructTag, args: MicrotaskQueueTestConfig, args_2: MicrotaskQueueTestConfig, args_3: MicrotaskQueueTestConfig, args_4: MicrotaskQueueTestConfig) -> Self = FlatTupleBaseUsize_2::<MicrotaskQueueTestConfig>::new);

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
pub struct FlatTuple<T0> {
    pub base: FlatTupleBase_2<T0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple9<T0, T5> {
    pub base: FlatTupleBaseUsize<T0, T5>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple3<T0> {
    pub base: FlatTupleBase3<T0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple4<T0> {
    pub base: FlatTupleBaseUsize_2<T0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatTuple11<T0, T5> {
    pub base: FlatTupleBase<T0, T5>,
}

impl<T0: Copy> FlatTuple<T0> {
    #[inline]
    pub unsafe fn new(tag: FlatTupleConstructTag, args: T0, args_2: T0) -> Self {
        Self { base: FlatTupleBase_2::<T0>::new(tag, args, args_2) }
    }
}

impl<T0: Copy, T5: Copy> FlatTuple9<T0, T5> {
    #[inline]
    pub unsafe fn new(
        tag: FlatTupleConstructTag,
        args: T0,
        args_2: T0,
        args_3: T0,
        args_4: T0,
        args_5: T0,
        args_6: T5,
        args_7: T5,
        args_8: T5,
        args_9: T5,
    ) -> Self {
        Self {
            base: FlatTupleBaseUsize::<T0, T5>::new(
                tag, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
            ),
        }
    }
}

impl<T0: Copy> FlatTuple3<T0> {
    #[inline]
    pub unsafe fn new(tag: FlatTupleConstructTag, args: T0, args_2: T0, args_3: T0) -> Self {
        Self { base: FlatTupleBase3::<T0>::new(tag, args, args_2, args_3) }
    }
}

impl<T0: Copy> FlatTuple4<T0> {
    #[inline]
    pub unsafe fn new<T: Copy>(tag: FlatTupleConstructTag, args: T, args_2: T, args_3: T, args_4: T) -> Self
    where
        FlatTupleBaseUsize_2<T0>: NewWithFlatTupleConstructTag<T>,
    {
        Self {
            base: <FlatTupleBaseUsize_2<T0> as NewWithFlatTupleConstructTag<T>>::new(tag, args, args_2, args_3, args_4),
        }
    }
}

impl<T0: Copy, T5: Copy> FlatTuple11<T0, T5> {
    #[inline]
    pub unsafe fn new(
        tag: FlatTupleConstructTag,
        args: T0,
        args_2: T0,
        args_3: T0,
        args_4: T0,
        args_5: T0,
        args_6: T5,
        args_7: T5,
        args_8: T5,
        args_9: T5,
        args_10: T5,
        args_11: T5,
    ) -> Self {
        Self {
            base: FlatTupleBase::<T0, T5>::new(
                tag, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
            ),
        }
    }
}

pub trait NewWithFlatTupleConstructTag<T>: Sized {
    unsafe fn new(p1: FlatTupleConstructTag, args: T, args_2: T, args_3: T, args_4: T) -> Self;
}
