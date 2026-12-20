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

use crate::test_::unittests::heap::base::active_system_pages_unittest::{
    ActiveSystemPagesTest_AddFullBitset_Test, ActiveSystemPagesTest_AddUnalignedRange_Test,
    ActiveSystemPagesTest_Add_Test, ActiveSystemPagesTest_Clear_Test, ActiveSystemPagesTest_ReduceFullBitset_Test,
    ActiveSystemPagesTest_Reduce_Test,
};
use crate::test_::unittests::heap::base::basic_slot_set_unittest::{
    BasicSlotSet_InsertAndLookup1_Test, BasicSlotSet_InsertAndLookup2_Test, BasicSlotSet_IterateFromHalfway_Test,
    BasicSlotSet_Iterate_Test, BasicSlotSet_RemoveRange_Test, BasicSlotSet_Remove_Test,
};
use crate::test_::unittests::heap::base::bytes_unittest::{
    BytesAndDurationTest_Clear_Test, BytesAndDurationTest_Empty_Test, BytesAndDurationTest_InitialAsAverage_Test,
    BytesAndDurationTest_MakeBytesAndDuration_Test, BytesAndDurationTest_MaxSpeed_Test,
    BytesAndDurationTest_MinSpeed_Test, BytesAndDurationTest_RingBufferAverage_Test,
    BytesAndDurationTest_SelectedDuration_Test, SmoothedBytesAndDuration_Update_Test,
    SmoothedBytesAndDuration_ZeroDelta_Test,
};
use crate::test_::unittests::heap::base::incremental_marking_schedule_unittest::{
    IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
    IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test,
    IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test,
    IncrementalMarkingScheduleTest_EmptyStepDuration_Test,
    IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test,
    IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test,
    IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test,
    IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test,
};
use crate::test_::unittests::heap::base::worklist_unittest::{
    WorkListTest_Clear_Test, WorkListTest_CreateEmpty_Test, WorkListTest_FlushToGlobalPopSegment_Test,
    WorkListTest_FlushToGlobalPushSegment_Test, WorkListTest_GlobalUpdateNull_Test, WorkListTest_GlobalUpdate_Test,
    WorkListTest_LocalClear_Test, WorkListTest_LocalPushPop_Test, WorkListTest_LocalPushStaysPrivate_Test,
    WorkListTest_MergeGlobalPool_Test, WorkListTest_MultipleSegmentsStolen_Test, WorkListTest_SegmentClear_Test,
    WorkListTest_SegmentCreate_Test, WorkListTest_SegmentIsEmpty_Test, WorkListTest_SegmentIsFull_Test,
    WorkListTest_SegmentPushPop_Test, WorkListTest_SegmentPush_Test, WorkListTest_SegmentUpdateFalse_Test,
    WorkListTest_SegmentUpdate_Test, WorkListTest_SingleSegmentSteal_Test,
};
use crate::test_::wasm_api_tests::callbacks::{
    WasmCapiCallbacksTest_GC_Test, WasmCapiCallbacksTest_Trap_Test,
    WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test, WasmCapiTest_DirectCallCapiFunction_Test,
    WasmCapiTest_FuncRefCallbackAndReturn_Test, WasmCapiTest_Recursion_Test,
};
use crate::test_::wasm_api_tests::finalize::{
    WasmCapiTest_CapiFunctionLifetimes_Test, WasmCapiTest_InstanceFinalization_Test,
};
use crate::test_::wasm_api_tests::globals::WasmCapiTest_Globals_Test;
use crate::test_::wasm_api_tests::hostref::WasmCapiTest_HostRef_Test;
use crate::test_::wasm_api_tests::memory::WasmCapiTest_Memory_Test;
use crate::test_::wasm_api_tests::multi_return::WasmCapiTest_MultiReturn_Test;
use crate::test_::wasm_api_tests::reflect::WasmCapiTest_Reflect_Test;
use crate::test_::wasm_api_tests::regressions::WasmCapiTest_Regressions_Test;
use crate::test_::wasm_api_tests::serialize::WasmCapiTest_Serialize_Test;
use crate::test_::wasm_api_tests::startup_errors::WasmCapiTest_StartupErrors_Test;
use crate::test_::wasm_api_tests::table::WasmCapiTest_Table_Test;
use crate::test_::wasm_api_tests::threads::{WasmCapiTest_MultiStoresOneThread_Test, WasmCapiTest_Threads_Test};
use crate::test_::wasm_api_tests::traps::WasmCapiTest_Traps_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FloatingPoint, TestFactoryBase, TestFactoryImpl, TestFactoryImpl_vtable,
};

impl FloatingPoint<f64, usize> {
    // Constants.

    /// # of bits in a number.
    pub const internal_kBitCount_8e2d9: usize = 8 * size_of::<f64>();

    /// # of fraction bits in a number.
    pub const internal_kFractionBitCount_5bb55: usize = 53 - 1;

    /// # of exponent bits in a number.
    pub const internal_kExponentBitCount_39539: usize =
        Self::internal_kBitCount_8e2d9 - 1 - Self::internal_kFractionBitCount_5bb55;

    /// The mask for the sign bit.
    pub const internal_kSignBitMask_04ab6: usize = 1 << (Self::internal_kBitCount_8e2d9 - 1);

    /// The mask for the fraction bits.
    pub const internal_kFractionBitMask_15885: usize = !0 >> (Self::internal_kExponentBitCount_39539 + 1);

    /// The mask for the exponent bits.
    pub const internal_kExponentBitMask_af648: usize =
        !(Self::internal_kSignBitMask_04ab6 | Self::internal_kFractionBitMask_15885);

    /// Returns the exponent bits of this number.
    #[inline]
    pub unsafe fn internal_exponent_bits_const_8ead5(self) -> usize {
        Self::internal_kExponentBitMask_af648 & self.bits_
    }

    /// Returns the fraction bits of this number.
    #[inline]
    pub unsafe fn internal_fraction_bits_const_68fa1(self) -> usize {
        Self::internal_kFractionBitMask_15885 & self.bits_
    }

    /// Returns true if and only if this is NAN (not a number).
    #[inline]
    pub unsafe fn internal_is_nan_const_0a2e4(self) -> bool {
        // It's a NAN if the exponent bits are all ones and the fraction
        // bits are not entirely zeros.
        self.internal_exponent_bits_const_8ead5() == Self::internal_kExponentBitMask_af648
            && self.internal_fraction_bits_const_68fa1() != 0
    }

    /// Returns true if and only if this number is at most kMaxUlps ULP's away
    /// from rhs.  In particular, this function:
    ///
    ///   - returns false if either number is (or both are) NAN.
    ///   - treats really large numbers as almost equal to infinity.
    ///   - thinks +0.0 and -0.0 are 0 ULP's apart.
    #[inline]
    pub unsafe fn AlmostEquals_Double_ref(self, rhs: *const Self) -> bool {
        // The IEEE standard says that any comparison operation involving
        // a NAN must return false.
        if self.internal_is_nan_const_0a2e4() || (*rhs).internal_is_nan_const_0a2e4() {
            return false;
        }
        Self::DistanceBetweenSignAndMagnitudeNumbers_usize(self.bits_, (*rhs).bits_) <= kMaxUlps as usize
    }

    /// Converts an integer from the sign-and-magnitude representation to
    /// the biased representation.  More precisely, let N be 2 to the
    /// power of (kBitCount - 1), an integer x is represented by the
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
    pub unsafe fn SignAndMagnitudeToBiased_usize(sam: usize) -> usize {
        if (Self::internal_kSignBitMask_04ab6 & sam) != 0 {
            // sam represents a negative number.
            (!sam).wrapping_add(1)
        } else {
            // sam represents a positive number.
            Self::internal_kSignBitMask_04ab6 | sam
        }
    }

    /// Given two numbers in the sign-and-magnitude representation,
    /// returns the distance between them as an unsigned number.
    #[inline]
    pub unsafe fn DistanceBetweenSignAndMagnitudeNumbers_usize(sam1: usize, sam2: usize) -> usize {
        let biased1 = Self::SignAndMagnitudeToBiased_usize(sam1);
        let biased2 = Self::SignAndMagnitudeToBiased_usize(sam2);
        if biased1 >= biased2 { biased1.wrapping_sub(biased2) } else { biased2.wrapping_sub(biased1) }
    }
}

impl FloatingPoint<f32, u32> {
    pub const internal_kBitCount_16e1f: usize = 8 * size_of::<f32>();

    pub const internal_kFractionBitCount_aa87f: usize = 24 - 1;

    pub const internal_kExponentBitCount_b8a95: usize =
        Self::internal_kBitCount_16e1f - 1 - Self::internal_kFractionBitCount_aa87f;

    pub const internal_kSignBitMask_bf398: u32 = 1 << (Self::internal_kBitCount_16e1f - 1);

    pub const internal_kFractionBitMask_67c05: u32 = !0 >> (Self::internal_kExponentBitCount_b8a95 + 1);

    pub const internal_kExponentBitMask_b9cca: u32 =
        !(Self::internal_kSignBitMask_bf398 | Self::internal_kFractionBitMask_67c05);

    #[inline]
    pub unsafe fn internal_exponent_bits_const_fba25(self) -> u32 { Self::internal_kExponentBitMask_b9cca & self.bits_ }

    #[inline]
    pub unsafe fn internal_fraction_bits_const_db7d2(self) -> u32 { Self::internal_kFractionBitMask_67c05 & self.bits_ }

    #[inline]
    pub unsafe fn internal_is_nan_const_10933(self) -> bool {
        // It's a NAN if the exponent bits are all ones and the fraction
        // bits are not entirely zeros.
        self.internal_exponent_bits_const_fba25() == Self::internal_kExponentBitMask_b9cca
            && self.internal_fraction_bits_const_db7d2() != 0
    }

    #[inline]
    pub unsafe fn AlmostEquals(self, rhs: *const Self) -> bool {
        // The IEEE standard says that any comparison operation involving
        // a NAN must return false.
        if self.internal_is_nan_const_10933() || (*rhs).internal_is_nan_const_10933() {
            return false;
        }
        Self::DistanceBetweenSignAndMagnitudeNumbers(self.bits_, (*rhs).bits_) <= kMaxUlps
    }

    #[inline]
    pub unsafe fn SignAndMagnitudeToBiased(sam: u32) -> u32 {
        if (Self::internal_kSignBitMask_bf398 & sam) != 0 {
            // sam represents a negative number.
            (!sam).wrapping_add(1)
        } else {
            // sam represents a positive number.
            Self::internal_kSignBitMask_bf398 | sam
        }
    }

    #[inline]
    pub unsafe fn DistanceBetweenSignAndMagnitudeNumbers(sam1: u32, sam2: u32) -> u32 {
        let biased1 = Self::SignAndMagnitudeToBiased(sam1);
        let biased2 = Self::SignAndMagnitudeToBiased(sam2);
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
pub const kMaxUlps: u32 = 4;

pub static TypeIdHelper_IncrementalMarkingScheduleTest_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_Test_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_FailureTest_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_WasmCapiCallbacksTest_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_WasmCapiTest_dummy_: rt::Global<bool> = rt::Global::new(false);

/// GetTypeId<T>() returns the ID of type T.  Different values will be
/// returned for different types.  Calling the function twice with the
/// same type argument is guaranteed to return the same ID.
pub unsafe fn GetTypeId_IncrementalMarkingScheduleTest() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy_ variable for each T used to instantiate
    // the template.  Therefore, the address of dummy_ is guaranteed to
    // be unique.
    TypeIdHelper_IncrementalMarkingScheduleTest_dummy_.p() as *const rt::c_void
}

pub unsafe fn GetTypeId_Test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy_ variable for each T used to instantiate
    // the template.  Therefore, the address of dummy_ is guaranteed to
    // be unique.
    TypeIdHelper_Test_dummy_.p() as *const rt::c_void
}

pub unsafe fn GetTypeId_FailureTest() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy_ variable for each T used to instantiate
    // the template.  Therefore, the address of dummy_ is guaranteed to
    // be unique.
    TypeIdHelper_FailureTest_dummy_.p() as *const rt::c_void
}

pub unsafe fn GetTypeId_WasmCapiCallbacksTest() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy_ variable for each T used to instantiate
    // the template.  Therefore, the address of dummy_ is guaranteed to
    // be unique.
    TypeIdHelper_WasmCapiCallbacksTest_dummy_.p() as *const rt::c_void
}

pub unsafe fn GetTypeId_WasmCapiTest() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy_ variable for each T used to instantiate
    // the template.  Therefore, the address of dummy_ is guaranteed to
    // be unique.
    TypeIdHelper_WasmCapiTest_dummy_.p() as *const rt::c_void
}

/// This class provides implementation of TestFactoryBase interface.
/// It is used in TEST and TEST_F macros.
pub static TestFactoryImpl_4ff3_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<ActiveSystemPagesTest_AddFullBitset_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<ActiveSystemPagesTest_AddFullBitset_Test> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTest_AddFullBitset_Test>::internal_dtor_aad2a,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTest_AddFullBitset_Test>::internal_dtor_aad2a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<ActiveSystemPagesTest_AddFullBitset_Test>::internal_CreateTest_ccd3461bd7239c56,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<ActiveSystemPagesTest_AddFullBitset_Test> {
    #[inline]
    pub unsafe fn internal_new_a360c() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_4ff3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_aad2a(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_ccd3461bd7239c56(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_AddFullBitset_Test>())
            as *mut ActiveSystemPagesTest_AddFullBitset_Test;
        ActiveSystemPagesTest_AddFullBitset_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_8b6b_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<ActiveSystemPagesTest_AddUnalignedRange_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<ActiveSystemPagesTest_AddUnalignedRange_Test> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTest_AddUnalignedRange_Test>::internal_dtor_66f37,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTest_AddUnalignedRange_Test>::internal_dtor_66f37(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<ActiveSystemPagesTest_AddUnalignedRange_Test>::internal_CreateTest_d647d,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<ActiveSystemPagesTest_AddUnalignedRange_Test> {
    #[inline]
    pub unsafe fn internal_new_b7aa3() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_8b6b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_66f37(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_d647d(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_AddUnalignedRange_Test>())
            as *mut ActiveSystemPagesTest_AddUnalignedRange_Test;
        ActiveSystemPagesTest_AddUnalignedRange_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_ActiveSystemPagesTest_Add_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<ActiveSystemPagesTest_Add_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<ActiveSystemPagesTest_Add_Test> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTest_Add_Test>::internal_dtor_ba3f2,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTest_Add_Test>::internal_dtor_ba3f2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<ActiveSystemPagesTest_Add_Test>::internal_CreateTest_d9945,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<ActiveSystemPagesTest_Add_Test> {
    #[inline]
    pub unsafe fn internal_new_22aab() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_ActiveSystemPagesTest_Add_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_ba3f2(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_d9945(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_Add_Test>()) as *mut ActiveSystemPagesTest_Add_Test;
        ActiveSystemPagesTest_Add_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<ActiveSystemPagesTest_Clear_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<ActiveSystemPagesTest_Clear_Test> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTest_Clear_Test>::internal_dtor_dd767,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTest_Clear_Test>::internal_dtor_dd767(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<ActiveSystemPagesTest_Clear_Test>::internal_CreateTest_505df,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<ActiveSystemPagesTest_Clear_Test> {
    #[inline]
    pub unsafe fn internal_new_e0f60() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_dd767(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_505df(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<ActiveSystemPagesTest_Clear_Test>()) as *mut ActiveSystemPagesTest_Clear_Test;
        ActiveSystemPagesTest_Clear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_7d32_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<ActiveSystemPagesTest_ReduceFullBitset_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<ActiveSystemPagesTest_ReduceFullBitset_Test> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTest_ReduceFullBitset_Test>::internal_dtor_b6739,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTest_ReduceFullBitset_Test>::internal_dtor_b6739(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<ActiveSystemPagesTest_ReduceFullBitset_Test>::internal_CreateTest_37108,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<ActiveSystemPagesTest_ReduceFullBitset_Test> {
    #[inline]
    pub unsafe fn internal_new_a30fd() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_7d32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_b6739(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_37108(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_ReduceFullBitset_Test>())
            as *mut ActiveSystemPagesTest_ReduceFullBitset_Test;
        ActiveSystemPagesTest_ReduceFullBitset_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_be43_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<ActiveSystemPagesTest_Reduce_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<ActiveSystemPagesTest_Reduce_Test> {
        destroy: TestFactoryImpl::<ActiveSystemPagesTest_Reduce_Test>::internal_dtor_97e59,
        delete: |p0| unsafe {
            TestFactoryImpl::<ActiveSystemPagesTest_Reduce_Test>::internal_dtor_97e59(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<ActiveSystemPagesTest_Reduce_Test>::internal_CreateTest_dcc03,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<ActiveSystemPagesTest_Reduce_Test> {
    #[inline]
    pub unsafe fn internal_new_d5ccc() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_be43_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_97e59(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_dcc03(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<ActiveSystemPagesTest_Reduce_Test>()) as *mut ActiveSystemPagesTest_Reduce_Test;
        ActiveSystemPagesTest_Reduce_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_d71e_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BasicSlotSet_InsertAndLookup1_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BasicSlotSet_InsertAndLookup1_Test> {
        destroy: TestFactoryImpl::<BasicSlotSet_InsertAndLookup1_Test>::internal_dtor_1cb05,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSet_InsertAndLookup1_Test>::internal_dtor_1cb05(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BasicSlotSet_InsertAndLookup1_Test>::internal_CreateTest_0442a,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BasicSlotSet_InsertAndLookup1_Test> {
    #[inline]
    pub unsafe fn internal_new_24329() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_d71e_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_1cb05(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_0442a(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_InsertAndLookup1_Test>())
            as *mut BasicSlotSet_InsertAndLookup1_Test;
        BasicSlotSet_InsertAndLookup1_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_61ba_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BasicSlotSet_InsertAndLookup2_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BasicSlotSet_InsertAndLookup2_Test> {
        destroy: TestFactoryImpl::<BasicSlotSet_InsertAndLookup2_Test>::internal_dtor_cbf96,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSet_InsertAndLookup2_Test>::internal_dtor_cbf96(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BasicSlotSet_InsertAndLookup2_Test>::internal_CreateTest_2dbe7,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BasicSlotSet_InsertAndLookup2_Test> {
    #[inline]
    pub unsafe fn internal_new_01047() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_61ba_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_cbf96(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_2dbe7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_InsertAndLookup2_Test>())
            as *mut BasicSlotSet_InsertAndLookup2_Test;
        BasicSlotSet_InsertAndLookup2_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_96d0_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BasicSlotSet_IterateFromHalfway_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BasicSlotSet_IterateFromHalfway_Test> {
        destroy: TestFactoryImpl::<BasicSlotSet_IterateFromHalfway_Test>::internal_dtor_2b92f,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSet_IterateFromHalfway_Test>::internal_dtor_2b92f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BasicSlotSet_IterateFromHalfway_Test>::internal_CreateTest_e0525,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BasicSlotSet_IterateFromHalfway_Test> {
    #[inline]
    pub unsafe fn internal_new_ec02d() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_96d0_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2b92f(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_e0525(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_IterateFromHalfway_Test>())
            as *mut BasicSlotSet_IterateFromHalfway_Test;
        BasicSlotSet_IterateFromHalfway_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_BasicSlotSet_Iterate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BasicSlotSet_Iterate_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BasicSlotSet_Iterate_Test> {
        destroy: TestFactoryImpl::<BasicSlotSet_Iterate_Test>::internal_dtor_a43ac,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSet_Iterate_Test>::internal_dtor_a43ac(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BasicSlotSet_Iterate_Test>::internal_CreateTest_b717afb287dfed16,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BasicSlotSet_Iterate_Test> {
    #[inline]
    pub unsafe fn internal_new_dd64d() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_BasicSlotSet_Iterate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_a43ac(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_b717afb287dfed16(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_Iterate_Test>()) as *mut BasicSlotSet_Iterate_Test;
        BasicSlotSet_Iterate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_BasicSlotSet_RemoveRange_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BasicSlotSet_RemoveRange_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BasicSlotSet_RemoveRange_Test> {
        destroy: TestFactoryImpl::<BasicSlotSet_RemoveRange_Test>::internal_dtor_5de1d,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSet_RemoveRange_Test>::internal_dtor_5de1d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BasicSlotSet_RemoveRange_Test>::internal_CreateTest_381a9,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BasicSlotSet_RemoveRange_Test> {
    #[inline]
    pub unsafe fn internal_new_37b6c() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_BasicSlotSet_RemoveRange_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_5de1d(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_381a9(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_RemoveRange_Test>()) as *mut BasicSlotSet_RemoveRange_Test;
        BasicSlotSet_RemoveRange_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_BasicSlotSet_Remove_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BasicSlotSet_Remove_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BasicSlotSet_Remove_Test> {
        destroy: TestFactoryImpl::<BasicSlotSet_Remove_Test>::internal_dtor_69d3e,
        delete: |p0| unsafe {
            TestFactoryImpl::<BasicSlotSet_Remove_Test>::internal_dtor_69d3e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BasicSlotSet_Remove_Test>::internal_CreateTest_c77e0,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BasicSlotSet_Remove_Test> {
    #[inline]
    pub unsafe fn internal_new_30f87() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_BasicSlotSet_Remove_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_69d3e(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_c77e0(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_Remove_Test>()) as *mut BasicSlotSet_Remove_Test;
        BasicSlotSet_Remove_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_BytesAndDurationTest_Clear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_Clear_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_Clear_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_Clear_Test>::internal_dtor_9b853,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_Clear_Test>::internal_dtor_9b853(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_Clear_Test>::internal_CreateTest_38c81,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_Clear_Test> {
    #[inline]
    pub unsafe fn internal_new_3df49() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_BytesAndDurationTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_9b853(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_38c81(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<BytesAndDurationTest_Clear_Test>()) as *mut BytesAndDurationTest_Clear_Test;
        BytesAndDurationTest_Clear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_BytesAndDurationTest_Empty_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_Empty_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_Empty_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_Empty_Test>::internal_dtor_d0593,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_Empty_Test>::internal_dtor_d0593(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_Empty_Test>::internal_CreateTest_7fab2,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_Empty_Test> {
    #[inline]
    pub unsafe fn internal_new_6321f() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_BytesAndDurationTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_d0593(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_7fab2(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<BytesAndDurationTest_Empty_Test>()) as *mut BytesAndDurationTest_Empty_Test;
        BytesAndDurationTest_Empty_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_927a_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_InitialAsAverage_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_InitialAsAverage_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_InitialAsAverage_Test>::internal_dtor_a87d0,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_InitialAsAverage_Test>::internal_dtor_a87d0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_InitialAsAverage_Test>::internal_CreateTest_5b66d,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_InitialAsAverage_Test> {
    #[inline]
    pub unsafe fn internal_new_a251f() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_927a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_a87d0(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_5b66d(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_InitialAsAverage_Test>())
            as *mut BytesAndDurationTest_InitialAsAverage_Test;
        BytesAndDurationTest_InitialAsAverage_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_3545_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_MakeBytesAndDuration_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_MakeBytesAndDuration_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_MakeBytesAndDuration_Test>::internal_dtor_e5190,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_MakeBytesAndDuration_Test>::internal_dtor_e5190(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_MakeBytesAndDuration_Test>::internal_CreateTest_386f9,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_MakeBytesAndDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_77d05() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_3545_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_e5190(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_386f9(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_MakeBytesAndDuration_Test>())
            as *mut BytesAndDurationTest_MakeBytesAndDuration_Test;
        BytesAndDurationTest_MakeBytesAndDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_9acf_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_MaxSpeed_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_MaxSpeed_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_MaxSpeed_Test>::internal_dtor_4e1f8,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_MaxSpeed_Test>::internal_dtor_4e1f8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_MaxSpeed_Test>::internal_CreateTest_c26de,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_MaxSpeed_Test> {
    #[inline]
    pub unsafe fn internal_new_f6b33() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_9acf_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_4e1f8(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_c26de(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_MaxSpeed_Test>())
            as *mut BytesAndDurationTest_MaxSpeed_Test;
        BytesAndDurationTest_MaxSpeed_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_3408_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_MinSpeed_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_MinSpeed_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_MinSpeed_Test>::internal_dtor_25359,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_MinSpeed_Test>::internal_dtor_25359(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_MinSpeed_Test>::internal_CreateTest_691e7c4db4cff6e5,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_MinSpeed_Test> {
    #[inline]
    pub unsafe fn internal_new_abf82() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_3408_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_25359(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_691e7c4db4cff6e5(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_MinSpeed_Test>())
            as *mut BytesAndDurationTest_MinSpeed_Test;
        BytesAndDurationTest_MinSpeed_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_f50f_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_RingBufferAverage_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_RingBufferAverage_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_RingBufferAverage_Test>::internal_dtor_37ae4,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_RingBufferAverage_Test>::internal_dtor_37ae4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_RingBufferAverage_Test>::internal_CreateTest_81294,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_RingBufferAverage_Test> {
    #[inline]
    pub unsafe fn internal_new_afd36() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_f50f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_37ae4(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_81294(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_RingBufferAverage_Test>())
            as *mut BytesAndDurationTest_RingBufferAverage_Test;
        BytesAndDurationTest_RingBufferAverage_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_ec56_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<BytesAndDurationTest_SelectedDuration_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<BytesAndDurationTest_SelectedDuration_Test> {
        destroy: TestFactoryImpl::<BytesAndDurationTest_SelectedDuration_Test>::internal_dtor_10250,
        delete: |p0| unsafe {
            TestFactoryImpl::<BytesAndDurationTest_SelectedDuration_Test>::internal_dtor_10250(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<BytesAndDurationTest_SelectedDuration_Test>::internal_CreateTest_0a476,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<BytesAndDurationTest_SelectedDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_b267c() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_ec56_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_10250(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_0a476(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_SelectedDuration_Test>())
            as *mut BytesAndDurationTest_SelectedDuration_Test;
        BytesAndDurationTest_SelectedDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_89d2_VTABLE: rt::Const<(
    rt::VTable<
        TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test>,
    >,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test> {
                destroy: TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
                >::internal_dtor_3a3f0,
                delete: |p0| unsafe {
                    TestFactoryImpl::<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test>::internal_dtor_3a3f0(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                CreateTest: TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
                >::internal_CreateTest_bb1b7,
                _of: std::marker::PhantomData,
            },
    },
));

impl TestFactoryImpl<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test> {
    #[inline]
    pub unsafe fn internal_new_04fc2() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_89d2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_3a3f0(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_bb1b7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<
            IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
        >())
            as *mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test;
        IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_bfb5_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test> {
                        destroy: TestFactoryImpl::<
                            IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test,
                        >::internal_dtor_651f2,
                        delete: |p0| unsafe {
                            TestFactoryImpl::<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test>::internal_dtor_651f2(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        CreateTest: TestFactoryImpl::<
                            IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test,
                        >::internal_CreateTest_66abd,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl TestFactoryImpl<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_a36aa() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_bfb5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_651f2(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_66abd(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test>())
                as *mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test;
        IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_c29c_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test> {
        destroy: TestFactoryImpl::<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>::internal_dtor_8febe,
        delete: |p0| unsafe {
            TestFactoryImpl::<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>::internal_dtor_8febe(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest:
            TestFactoryImpl::<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>::internal_CreateTest_9eaa7,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test> {
    #[inline]
    pub unsafe fn internal_new_d963f() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_c29c_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_8febe(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_9eaa7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>())
            as *mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test;
        IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_a449_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test> {
        destroy: TestFactoryImpl::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>::internal_dtor_72022,
        delete: |p0| unsafe {
            TestFactoryImpl::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>::internal_dtor_72022(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>::internal_CreateTest_b7cff,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<IncrementalMarkingScheduleTest_EmptyStepDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_dc0bd() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_a449_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_72022(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_b7cff(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>())
            as *mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test;
        IncrementalMarkingScheduleTest_EmptyStepDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_ac96_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test> { destroy: TestFactoryImpl::<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>::internal_dtor_ebfb4, delete: |p0| unsafe {
        TestFactoryImpl::<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>::internal_dtor_ebfb4(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, CreateTest: TestFactoryImpl::<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>::internal_CreateTest_463a7, _of: std::marker::PhantomData } },
));

impl TestFactoryImpl<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_d74e5() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_ac96_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_ebfb4(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_463a7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>())
            as *mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test;
        IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_fa16_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test> {
        destroy: TestFactoryImpl::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>::internal_dtor_b86f9,
        delete: |p0| unsafe {
            TestFactoryImpl::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>::internal_dtor_b86f9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest:
            TestFactoryImpl::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>::internal_CreateTest_e150c,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test> {
    #[inline]
    pub unsafe fn internal_new_47576() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_fa16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_b86f9(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_e150c(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>())
            as *mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test;
        IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_feda_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test> {
                        destroy: TestFactoryImpl::<
                            IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test,
                        >::internal_dtor_24903,
                        delete: |p0| unsafe {
                            TestFactoryImpl::<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test>::internal_dtor_24903(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        CreateTest: TestFactoryImpl::<
                            IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test,
                        >::internal_CreateTest_b49da,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl TestFactoryImpl<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_71a1d() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_feda_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_24903(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_b49da(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test>())
            as *mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test;
        IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_bcf7_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    TestFactoryImpl_vtable::<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test> {
                        destroy: TestFactoryImpl::<
                            IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test,
                        >::internal_dtor_1ebd5,
                        delete: |p0| unsafe {
                            TestFactoryImpl::<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test>::internal_dtor_1ebd5(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        CreateTest: TestFactoryImpl::<
                            IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test,
                        >::internal_CreateTest_baa31,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl TestFactoryImpl<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test> {
    #[inline]
    pub unsafe fn internal_new_2c2e1() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_bcf7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_1ebd5(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_baa31(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test>())
                as *mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test;
        IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_7802_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<SmoothedBytesAndDuration_Update_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<SmoothedBytesAndDuration_Update_Test> {
        destroy: TestFactoryImpl::<SmoothedBytesAndDuration_Update_Test>::internal_dtor_1c98c,
        delete: |p0| unsafe {
            TestFactoryImpl::<SmoothedBytesAndDuration_Update_Test>::internal_dtor_1c98c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<SmoothedBytesAndDuration_Update_Test>::internal_CreateTest_b7eb8,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<SmoothedBytesAndDuration_Update_Test> {
    #[inline]
    pub unsafe fn internal_new_7a7e8() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_7802_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_1c98c(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_b7eb8(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<SmoothedBytesAndDuration_Update_Test>())
            as *mut SmoothedBytesAndDuration_Update_Test;
        SmoothedBytesAndDuration_Update_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_d7f3_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<SmoothedBytesAndDuration_ZeroDelta_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<SmoothedBytesAndDuration_ZeroDelta_Test> {
        destroy: TestFactoryImpl::<SmoothedBytesAndDuration_ZeroDelta_Test>::internal_dtor_09133,
        delete: |p0| unsafe {
            TestFactoryImpl::<SmoothedBytesAndDuration_ZeroDelta_Test>::internal_dtor_09133(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<SmoothedBytesAndDuration_ZeroDelta_Test>::internal_CreateTest_94129,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<SmoothedBytesAndDuration_ZeroDelta_Test> {
    #[inline]
    pub unsafe fn internal_new_ece29() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_d7f3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_09133(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_94129(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<SmoothedBytesAndDuration_ZeroDelta_Test>())
            as *mut SmoothedBytesAndDuration_ZeroDelta_Test;
        SmoothedBytesAndDuration_ZeroDelta_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_Clear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_Clear_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_Clear_Test> {
        destroy: TestFactoryImpl::<WorkListTest_Clear_Test>::internal_dtor_3c234,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_Clear_Test>::internal_dtor_3c234(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_Clear_Test>::internal_CreateTest_7f3ef,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_Clear_Test> {
    #[inline]
    pub unsafe fn internal_new_ba130() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_3c234(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_7f3ef(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_Clear_Test>()) as *mut WorkListTest_Clear_Test;
        WorkListTest_Clear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_CreateEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_CreateEmpty_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_CreateEmpty_Test> {
        destroy: TestFactoryImpl::<WorkListTest_CreateEmpty_Test>::internal_dtor_7e913,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_CreateEmpty_Test>::internal_dtor_7e913(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_CreateEmpty_Test>::internal_CreateTest_4c181,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_CreateEmpty_Test> {
    #[inline]
    pub unsafe fn internal_new_f7617() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_CreateEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_7e913(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_4c181(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_CreateEmpty_Test>()) as *mut WorkListTest_CreateEmpty_Test;
        WorkListTest_CreateEmpty_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_a4d7_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_FlushToGlobalPopSegment_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_FlushToGlobalPopSegment_Test> {
        destroy: TestFactoryImpl::<WorkListTest_FlushToGlobalPopSegment_Test>::internal_dtor_dd24a,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_FlushToGlobalPopSegment_Test>::internal_dtor_dd24a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_FlushToGlobalPopSegment_Test>::internal_CreateTest_5fdf9,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_FlushToGlobalPopSegment_Test> {
    #[inline]
    pub unsafe fn internal_new_b8c53() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_a4d7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_dd24a(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_5fdf9(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_FlushToGlobalPopSegment_Test>())
            as *mut WorkListTest_FlushToGlobalPopSegment_Test;
        WorkListTest_FlushToGlobalPopSegment_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_99f2_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_FlushToGlobalPushSegment_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_FlushToGlobalPushSegment_Test> {
        destroy: TestFactoryImpl::<WorkListTest_FlushToGlobalPushSegment_Test>::internal_dtor_c1ebd,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_FlushToGlobalPushSegment_Test>::internal_dtor_c1ebd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_FlushToGlobalPushSegment_Test>::internal_CreateTest_66b83,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_FlushToGlobalPushSegment_Test> {
    #[inline]
    pub unsafe fn internal_new_cf556() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_99f2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_c1ebd(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_66b83(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_FlushToGlobalPushSegment_Test>())
            as *mut WorkListTest_FlushToGlobalPushSegment_Test;
        WorkListTest_FlushToGlobalPushSegment_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_c7c9_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_GlobalUpdateNull_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_GlobalUpdateNull_Test> {
        destroy: TestFactoryImpl::<WorkListTest_GlobalUpdateNull_Test>::internal_dtor_4109d,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_GlobalUpdateNull_Test>::internal_dtor_4109d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_GlobalUpdateNull_Test>::internal_CreateTest_449db,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_GlobalUpdateNull_Test> {
    #[inline]
    pub unsafe fn internal_new_506bd() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_c7c9_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_4109d(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_449db(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_GlobalUpdateNull_Test>())
            as *mut WorkListTest_GlobalUpdateNull_Test;
        WorkListTest_GlobalUpdateNull_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_GlobalUpdate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_GlobalUpdate_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_GlobalUpdate_Test> {
        destroy: TestFactoryImpl::<WorkListTest_GlobalUpdate_Test>::internal_dtor_f04cd,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_GlobalUpdate_Test>::internal_dtor_f04cd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_GlobalUpdate_Test>::internal_CreateTest_948c4,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_GlobalUpdate_Test> {
    #[inline]
    pub unsafe fn internal_new_6e6f7() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_GlobalUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_f04cd(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_948c4(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_GlobalUpdate_Test>()) as *mut WorkListTest_GlobalUpdate_Test;
        WorkListTest_GlobalUpdate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_LocalClear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_LocalClear_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_LocalClear_Test> {
        destroy: TestFactoryImpl::<WorkListTest_LocalClear_Test>::internal_dtor_50f7b,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_LocalClear_Test>::internal_dtor_50f7b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_LocalClear_Test>::internal_CreateTest_fe722,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_LocalClear_Test> {
    #[inline]
    pub unsafe fn internal_new_e8bb9() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_LocalClear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_50f7b(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_fe722(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_LocalClear_Test>()) as *mut WorkListTest_LocalClear_Test;
        WorkListTest_LocalClear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_LocalPushPop_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_LocalPushPop_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_LocalPushPop_Test> {
        destroy: TestFactoryImpl::<WorkListTest_LocalPushPop_Test>::internal_dtor_98002,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_LocalPushPop_Test>::internal_dtor_98002(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_LocalPushPop_Test>::internal_CreateTest_79e1e,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_LocalPushPop_Test> {
    #[inline]
    pub unsafe fn internal_new_5829e() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_LocalPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_98002(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_79e1e(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_LocalPushPop_Test>()) as *mut WorkListTest_LocalPushPop_Test;
        WorkListTest_LocalPushPop_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_047d_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_LocalPushStaysPrivate_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_LocalPushStaysPrivate_Test> {
        destroy: TestFactoryImpl::<WorkListTest_LocalPushStaysPrivate_Test>::internal_dtor_95225,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_LocalPushStaysPrivate_Test>::internal_dtor_95225(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_LocalPushStaysPrivate_Test>::internal_CreateTest_55313,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_LocalPushStaysPrivate_Test> {
    #[inline]
    pub unsafe fn internal_new_2fcc9() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_047d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_95225(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_55313(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_LocalPushStaysPrivate_Test>())
            as *mut WorkListTest_LocalPushStaysPrivate_Test;
        WorkListTest_LocalPushStaysPrivate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_c83a_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_MergeGlobalPool_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_MergeGlobalPool_Test> {
        destroy: TestFactoryImpl::<WorkListTest_MergeGlobalPool_Test>::internal_dtor_138bf,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_MergeGlobalPool_Test>::internal_dtor_138bf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_MergeGlobalPool_Test>::internal_CreateTest_fdbe7,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_MergeGlobalPool_Test> {
    #[inline]
    pub unsafe fn internal_new_65b13() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_c83a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_138bf(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_fdbe7(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_MergeGlobalPool_Test>()) as *mut WorkListTest_MergeGlobalPool_Test;
        WorkListTest_MergeGlobalPool_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_cc9b_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_MultipleSegmentsStolen_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_MultipleSegmentsStolen_Test> {
        destroy: TestFactoryImpl::<WorkListTest_MultipleSegmentsStolen_Test>::internal_dtor_59142,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_MultipleSegmentsStolen_Test>::internal_dtor_59142(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_MultipleSegmentsStolen_Test>::internal_CreateTest_5e85b,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_MultipleSegmentsStolen_Test> {
    #[inline]
    pub unsafe fn internal_new_a4a6b() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_cc9b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_59142(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_5e85b(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_MultipleSegmentsStolen_Test>())
            as *mut WorkListTest_MultipleSegmentsStolen_Test;
        WorkListTest_MultipleSegmentsStolen_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentClear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentClear_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentClear_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentClear_Test>::internal_dtor_0cbf4,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentClear_Test>::internal_dtor_0cbf4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentClear_Test>::internal_CreateTest_05982,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentClear_Test> {
    #[inline]
    pub unsafe fn internal_new_1bafe() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_SegmentClear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_0cbf4(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_05982(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SegmentClear_Test>()) as *mut WorkListTest_SegmentClear_Test;
        WorkListTest_SegmentClear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentCreate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentCreate_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentCreate_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentCreate_Test>::internal_dtor_9d665,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentCreate_Test>::internal_dtor_9d665(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentCreate_Test>::internal_CreateTest_857b9,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentCreate_Test> {
    #[inline]
    pub unsafe fn internal_new_a4127() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentCreate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_9d665(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_857b9(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentCreate_Test>()) as *mut WorkListTest_SegmentCreate_Test;
        WorkListTest_SegmentCreate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentIsEmpty_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentIsEmpty_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentIsEmpty_Test>::internal_dtor_ca6d0,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentIsEmpty_Test>::internal_dtor_ca6d0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentIsEmpty_Test>::internal_CreateTest_9cc14,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentIsEmpty_Test> {
    #[inline]
    pub unsafe fn internal_new_a62a0() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_ca6d0(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_9cc14(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentIsEmpty_Test>()) as *mut WorkListTest_SegmentIsEmpty_Test;
        WorkListTest_SegmentIsEmpty_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentIsFull_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentIsFull_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentIsFull_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentIsFull_Test>::internal_dtor_dc1f2,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentIsFull_Test>::internal_dtor_dc1f2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentIsFull_Test>::internal_CreateTest_694d4,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentIsFull_Test> {
    #[inline]
    pub unsafe fn internal_new_06700() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentIsFull_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_dc1f2(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_694d4(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentIsFull_Test>()) as *mut WorkListTest_SegmentIsFull_Test;
        WorkListTest_SegmentIsFull_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentPushPop_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentPushPop_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentPushPop_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentPushPop_Test>::internal_dtor_ac5bf,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentPushPop_Test>::internal_dtor_ac5bf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentPushPop_Test>::internal_CreateTest_79db1,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentPushPop_Test> {
    #[inline]
    pub unsafe fn internal_new_44b7e() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_ac5bf(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_79db1(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentPushPop_Test>()) as *mut WorkListTest_SegmentPushPop_Test;
        WorkListTest_SegmentPushPop_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentPush_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentPush_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentPush_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentPush_Test>::internal_dtor_3cdc4,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentPush_Test>::internal_dtor_3cdc4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentPush_Test>::internal_CreateTest_8baa7,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentPush_Test> {
    #[inline]
    pub unsafe fn internal_new_bddcd() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_SegmentPush_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_3cdc4(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_8baa7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SegmentPush_Test>()) as *mut WorkListTest_SegmentPush_Test;
        WorkListTest_SegmentPush_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_f6f7_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentUpdateFalse_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentUpdateFalse_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentUpdateFalse_Test>::internal_dtor_ad730,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentUpdateFalse_Test>::internal_dtor_ad730(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentUpdateFalse_Test>::internal_CreateTest_12d43,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentUpdateFalse_Test> {
    #[inline]
    pub unsafe fn internal_new_5ee99() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_f6f7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_ad730(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_12d43(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SegmentUpdateFalse_Test>())
            as *mut WorkListTest_SegmentUpdateFalse_Test;
        WorkListTest_SegmentUpdateFalse_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WorkListTest_SegmentUpdate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SegmentUpdate_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SegmentUpdate_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SegmentUpdate_Test>::internal_dtor_71392,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SegmentUpdate_Test>::internal_dtor_71392(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SegmentUpdate_Test>::internal_CreateTest_7b7af,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SegmentUpdate_Test> {
    #[inline]
    pub unsafe fn internal_new_50147() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_71392(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_7b7af(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentUpdate_Test>()) as *mut WorkListTest_SegmentUpdate_Test;
        WorkListTest_SegmentUpdate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_3ae7_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WorkListTest_SingleSegmentSteal_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WorkListTest_SingleSegmentSteal_Test> {
        destroy: TestFactoryImpl::<WorkListTest_SingleSegmentSteal_Test>::internal_dtor_e7883,
        delete: |p0| unsafe {
            TestFactoryImpl::<WorkListTest_SingleSegmentSteal_Test>::internal_dtor_e7883(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WorkListTest_SingleSegmentSteal_Test>::internal_CreateTest_30461,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WorkListTest_SingleSegmentSteal_Test> {
    #[inline]
    pub unsafe fn internal_new_b9cf3() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_3ae7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_e7883(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_30461(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SingleSegmentSteal_Test>())
            as *mut WorkListTest_SingleSegmentSteal_Test;
        WorkListTest_SingleSegmentSteal_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiCallbacksTest_GC_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiCallbacksTest_GC_Test> {
        destroy: TestFactoryImpl::<WasmCapiCallbacksTest_GC_Test>::internal_dtor_55a07,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiCallbacksTest_GC_Test>::internal_dtor_55a07(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiCallbacksTest_GC_Test>::internal_CreateTest_ab28c,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiCallbacksTest_GC_Test> {
    #[inline]
    pub unsafe fn internal_new_764fd() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_55a07(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_ab28c(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiCallbacksTest_GC_Test>()) as *mut WasmCapiCallbacksTest_GC_Test;
        WasmCapiCallbacksTest_GC_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiCallbacksTest_Trap_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiCallbacksTest_Trap_Test> {
        destroy: TestFactoryImpl::<WasmCapiCallbacksTest_Trap_Test>::internal_dtor_08b7f,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiCallbacksTest_Trap_Test>::internal_dtor_08b7f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiCallbacksTest_Trap_Test>::internal_CreateTest_92165,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiCallbacksTest_Trap_Test> {
    #[inline]
    pub unsafe fn internal_new_dc4f6() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_08b7f(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_92165(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WasmCapiCallbacksTest_Trap_Test>()) as *mut WasmCapiCallbacksTest_Trap_Test;
        WasmCapiCallbacksTest_Trap_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_ec47_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_CapiFunctionLifetimes_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_CapiFunctionLifetimes_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_CapiFunctionLifetimes_Test>::internal_dtor_8e4c5,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_CapiFunctionLifetimes_Test>::internal_dtor_8e4c5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_CapiFunctionLifetimes_Test>::internal_CreateTest_db3f2,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_CapiFunctionLifetimes_Test> {
    #[inline]
    pub unsafe fn internal_new_86faf() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_ec47_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_8e4c5(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_db3f2(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_CapiFunctionLifetimes_Test>())
            as *mut WasmCapiTest_CapiFunctionLifetimes_Test;
        WasmCapiTest_CapiFunctionLifetimes_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_86bf_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>::internal_dtor_752c1,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>::internal_dtor_752c1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>::internal_CreateTest_d039d,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test> {
    #[inline]
    pub unsafe fn internal_new_8ee8b() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_86bf_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_752c1(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_d039d(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>())
            as *mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test;
        WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_4e96_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_DirectCallCapiFunction_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_DirectCallCapiFunction_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunction_Test>::internal_dtor_548c4,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunction_Test>::internal_dtor_548c4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunction_Test>::internal_CreateTest_bb1dd,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_DirectCallCapiFunction_Test> {
    #[inline]
    pub unsafe fn internal_new_f256c() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_4e96_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_548c4(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_bb1dd(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_DirectCallCapiFunction_Test>())
            as *mut WasmCapiTest_DirectCallCapiFunction_Test;
        WasmCapiTest_DirectCallCapiFunction_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_01ab_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_FuncRefCallbackAndReturn_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_FuncRefCallbackAndReturn_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_FuncRefCallbackAndReturn_Test>::internal_dtor_978c7,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_FuncRefCallbackAndReturn_Test>::internal_dtor_978c7(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_FuncRefCallbackAndReturn_Test>::internal_CreateTest_379b0,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_FuncRefCallbackAndReturn_Test> {
    #[inline]
    pub unsafe fn internal_new_f242b946acde8c5d() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_01ab_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_978c7(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_379b0(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_FuncRefCallbackAndReturn_Test>())
            as *mut WasmCapiTest_FuncRefCallbackAndReturn_Test;
        WasmCapiTest_FuncRefCallbackAndReturn_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Globals_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Globals_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Globals_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Globals_Test>::internal_dtor_0e795,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Globals_Test>::internal_dtor_0e795(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Globals_Test>::internal_CreateTest_61d64,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Globals_Test> {
    #[inline]
    pub unsafe fn internal_new_c7098() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Globals_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_0e795(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_61d64(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Globals_Test>()) as *mut WasmCapiTest_Globals_Test;
        WasmCapiTest_Globals_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_HostRef_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_HostRef_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_HostRef_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_HostRef_Test>::internal_dtor_64c79,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_HostRef_Test>::internal_dtor_64c79(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_HostRef_Test>::internal_CreateTest_a14ad,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_HostRef_Test> {
    #[inline]
    pub unsafe fn internal_new_738e3() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_HostRef_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_64c79(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_a14ad(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_HostRef_Test>()) as *mut WasmCapiTest_HostRef_Test;
        WasmCapiTest_HostRef_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_26dd_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_InstanceFinalization_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_InstanceFinalization_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_InstanceFinalization_Test>::internal_dtor_8d566,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_InstanceFinalization_Test>::internal_dtor_8d566(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_InstanceFinalization_Test>::internal_CreateTest_23287,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_InstanceFinalization_Test> {
    #[inline]
    pub unsafe fn internal_new_1f2eb() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_26dd_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_8d566(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_23287(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_InstanceFinalization_Test>())
            as *mut WasmCapiTest_InstanceFinalization_Test;
        WasmCapiTest_InstanceFinalization_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Memory_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Memory_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Memory_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Memory_Test>::internal_dtor_9e041,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Memory_Test>::internal_dtor_9e041(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Memory_Test>::internal_CreateTest_8ecf7,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Memory_Test> {
    #[inline]
    pub unsafe fn internal_new_66238() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Memory_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_9e041(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_8ecf7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Memory_Test>()) as *mut WasmCapiTest_Memory_Test;
        WasmCapiTest_Memory_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_MultiReturn_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_MultiReturn_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_MultiReturn_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_MultiReturn_Test>::internal_dtor_75a1e,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_MultiReturn_Test>::internal_dtor_75a1e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_MultiReturn_Test>::internal_CreateTest_2e86b,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_MultiReturn_Test> {
    #[inline]
    pub unsafe fn internal_new_0ce47() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_MultiReturn_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_75a1e(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_2e86b(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_MultiReturn_Test>()) as *mut WasmCapiTest_MultiReturn_Test;
        WasmCapiTest_MultiReturn_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_a15a_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_MultiStoresOneThread_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_MultiStoresOneThread_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_MultiStoresOneThread_Test>::internal_dtor_95514,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_MultiStoresOneThread_Test>::internal_dtor_95514(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_MultiStoresOneThread_Test>::internal_CreateTest_4ce25,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_MultiStoresOneThread_Test> {
    #[inline]
    pub unsafe fn internal_new_d83a7() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_a15a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_95514(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_4ce25(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_MultiStoresOneThread_Test>())
            as *mut WasmCapiTest_MultiStoresOneThread_Test;
        WasmCapiTest_MultiStoresOneThread_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Recursion_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Recursion_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Recursion_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Recursion_Test>::internal_dtor_dae2a,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Recursion_Test>::internal_dtor_dae2a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Recursion_Test>::internal_CreateTest_b51aa,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Recursion_Test> {
    #[inline]
    pub unsafe fn internal_new_1c7b4() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Recursion_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_dae2a(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_b51aa(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Recursion_Test>()) as *mut WasmCapiTest_Recursion_Test;
        WasmCapiTest_Recursion_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Reflect_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Reflect_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Reflect_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Reflect_Test>::internal_dtor_3780f,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Reflect_Test>::internal_dtor_3780f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Reflect_Test>::internal_CreateTest_51ab9,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Reflect_Test> {
    #[inline]
    pub unsafe fn internal_new_3dfe0() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Reflect_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_3780f(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_51ab9(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Reflect_Test>()) as *mut WasmCapiTest_Reflect_Test;
        WasmCapiTest_Reflect_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Regressions_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Regressions_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Regressions_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Regressions_Test>::internal_dtor_766c0,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Regressions_Test>::internal_dtor_766c0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Regressions_Test>::internal_CreateTest_4fb06,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Regressions_Test> {
    #[inline]
    pub unsafe fn internal_new_8120e() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Regressions_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_766c0(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_4fb06(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Regressions_Test>()) as *mut WasmCapiTest_Regressions_Test;
        WasmCapiTest_Regressions_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Serialize_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Serialize_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Serialize_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Serialize_Test>::internal_dtor_35211,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Serialize_Test>::internal_dtor_35211(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Serialize_Test>::internal_CreateTest_1dcc1,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Serialize_Test> {
    #[inline]
    pub unsafe fn internal_new_fe12b() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Serialize_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_35211(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_1dcc1(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Serialize_Test>()) as *mut WasmCapiTest_Serialize_Test;
        WasmCapiTest_Serialize_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_StartupErrors_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_StartupErrors_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_StartupErrors_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_StartupErrors_Test>::internal_dtor_95970,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_StartupErrors_Test>::internal_dtor_95970(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_StartupErrors_Test>::internal_CreateTest_4e611,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_StartupErrors_Test> {
    #[inline]
    pub unsafe fn internal_new_55fb3() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const TestFactoryImpl_WasmCapiTest_StartupErrors_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_95970(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_4e611(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WasmCapiTest_StartupErrors_Test>()) as *mut WasmCapiTest_StartupErrors_Test;
        WasmCapiTest_StartupErrors_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Table_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Table_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Table_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Table_Test>::internal_dtor_be561,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Table_Test>::internal_dtor_be561(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Table_Test>::internal_CreateTest_ae6b1,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Table_Test> {
    #[inline]
    pub unsafe fn internal_new_3878d() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Table_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_be561(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_ae6b1(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Table_Test>()) as *mut WasmCapiTest_Table_Test;
        WasmCapiTest_Table_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Threads_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Threads_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Threads_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Threads_Test>::internal_dtor_4ee7d,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Threads_Test>::internal_dtor_4ee7d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Threads_Test>::internal_CreateTest_3dde7,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Threads_Test> {
    #[inline]
    pub unsafe fn internal_new_1eb7e() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Threads_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_4ee7d(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_3dde7(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Threads_Test>()) as *mut WasmCapiTest_Threads_Test;
        WasmCapiTest_Threads_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

pub static TestFactoryImpl_WasmCapiTest_Traps_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_vtable<WasmCapiTest_Traps_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_vtable::<WasmCapiTest_Traps_Test> {
        destroy: TestFactoryImpl::<WasmCapiTest_Traps_Test>::internal_dtor_69110,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTest_Traps_Test>::internal_dtor_69110(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl::<WasmCapiTest_Traps_Test>::internal_CreateTest_9edcb,
        _of: std::marker::PhantomData,
    },
},));

impl TestFactoryImpl<WasmCapiTest_Traps_Test> {
    #[inline]
    pub unsafe fn internal_new_59035() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Traps_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_69110(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }

    #[inline]
    pub unsafe fn internal_CreateTest_9edcb(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Traps_Test>()) as *mut WasmCapiTest_Traps_Test;
        WasmCapiTest_Traps_Test::ctor(p_1);
        p_1 as *mut Test
    }
}
