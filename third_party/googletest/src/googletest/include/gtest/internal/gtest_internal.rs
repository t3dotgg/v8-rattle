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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, strchr_i8_ptr_i32_83a14, string};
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
    IncrementalMarkingScheduleTest, IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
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
    WasmCapiCallbacksTest, WasmCapiCallbacksTest_GC_Test, WasmCapiCallbacksTest_Trap_Test,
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
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTEST_FATAL, GTestLog, IsSpace,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, FailureTest, IsTrue};

// Returns the optimal edits to go from 'left' to 'right'.
// All edits cost the same, with replace having lower priority than
// add/remove.
// Simple implementation of the Wagner-Fischer algorithm.
// See https://en.wikipedia.org/wiki/Wagner-Fischer_algorithm
pub type EditType = u32;
pub const kMatch: EditType = 0;
pub const kAdd: EditType = 1;
pub const kRemove: EditType = 2;
pub const kReplace: EditType = 3;

// This template class represents an IEEE floating-point number
// (either single-precision or double-precision, depending on the
// template parameters).
//
// The purpose of this class is to do more sophisticated number
// comparison.  (Due to round-off error, etc, it's very unlikely that
// two floating-points will be equal exactly.  Hence a naive
// comparison by the == operation often doesn't work.)
//
// Format of IEEE floating-point:
//
//   The most-significant bit being the leftmost, an IEEE
//   floating-point looks like
//
//     sign_bit exponent_bits fraction_bits
//
//   Here, sign_bit is a single bit that designates the sign of the
//   number.
//
//   For float, there are 8 exponent bits and 23 fraction bits.
//
//   For double, there are 11 exponent bits and 52 fraction bits.
//
//   More details can be found at
//   https://en.wikipedia.org/wiki/IEEE_floating-point_standard.
//
// Template parameter:
//
//   RawType: the raw floating-point type (either float or double)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Double {
    pub bits_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float {
    pub bits_: u32,
}

impl Double {
    // # of bits in a number.
    pub const kBitCount: usize = 8 * size_of::<f64>();
}

impl Float {
    pub const kBitCount: usize = 8 * size_of::<f32>();
}

impl Double {
    // # of fraction bits in a number.
    pub const kFractionBitCount: usize = 53 - 1;
}

impl Float {
    pub const kFractionBitCount: usize = 24 - 1;
}

impl Double {
    // # of exponent bits in a number.
    pub const kExponentBitCount: usize = Self::kBitCount - 1 - Self::kFractionBitCount;
}

impl Float {
    pub const kExponentBitCount: usize = Self::kBitCount - 1 - Self::kFractionBitCount;
}

impl Double {
    // The mask for the sign bit.
    pub const kSignBitMask: usize = 1 << (Self::kBitCount - 1);
}

impl Float {
    pub const kSignBitMask: u32 = 1 << (Self::kBitCount - 1);
}

impl Double {
    // The mask for the fraction bits.
    pub const kFractionBitMask: usize = !0 >> (Self::kExponentBitCount + 1);
}

impl Float {
    pub const kFractionBitMask: u32 = !0 >> (Self::kExponentBitCount + 1);
}

impl Double {
    // The mask for the exponent bits.
    pub const kExponentBitMask: usize = !(Self::kSignBitMask | Self::kFractionBitMask);
}

impl Float {
    pub const kExponentBitMask: u32 = !(Self::kSignBitMask | Self::kFractionBitMask);
}

impl Double {
    // How many ULP's (Units in the Last Place) we want to tolerate when
    // comparing two numbers.  The larger the value, the more error we
    // allow.  A 0 value means that two numbers must be exactly the same
    // to be considered equal.
    //
    // The maximum error of a single floating-point operation is 0.5
    // units in the last place.  On Intel CPU's, all floating-point
    // calculations are done with 80-bit precision, while double has 64
    // bits.  Therefore, 4 should be enough for ordinary use.
    //
    // See the following article for more details on ULP:
    // https://randomascii.wordpress.com/2012/02/25/comparing-floating-point-numbers-2012-edition/
    pub const kMaxUlps: u32 = 4;
}

impl Float {
    pub const kMaxUlps: u32 = 4;
}

impl Double {
    // Constructs a FloatingPoint from a raw floating-point number.
    //
    // On an Intel CPU, passing a non-normalized NAN (Not a Number)
    // around may change its bits, although the new value is guaranteed
    // to be also a NAN.  Therefore, don't expect this constructor to
    // preserve the bits in x when x is a NAN.
    #[inline]
    pub unsafe fn new(x: f64) -> Self { Self { bits_: rt::bit_cast(x) } }
}

impl Float {
    #[inline]
    pub unsafe fn new(x: f32) -> Self { Self { bits_: rt::bit_cast(x) } }
}

impl Double {
    // Returns the exponent bits of this number.
    #[inline]
    pub unsafe fn exponent_bits(self) -> usize { Self::kExponentBitMask & self.bits_ }
}

impl Float {
    #[inline]
    pub unsafe fn exponent_bits(self) -> u32 { Self::kExponentBitMask & self.bits_ }
}

impl Double {
    // Returns the fraction bits of this number.
    #[inline]
    pub unsafe fn fraction_bits(self) -> usize { Self::kFractionBitMask & self.bits_ }
}

impl Float {
    #[inline]
    pub unsafe fn fraction_bits(self) -> u32 { Self::kFractionBitMask & self.bits_ }
}

impl Double {
    // Returns true if and only if this is NAN (not a number).
    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        // It's a NAN if the exponent bits are all ones and the fraction
        // bits are not entirely zeros.
        self.exponent_bits() == Self::kExponentBitMask && self.fraction_bits() != 0
    }
}

impl Float {
    #[inline]
    pub unsafe fn is_nan(self) -> bool {
        // It's a NAN if the exponent bits are all ones and the fraction
        // bits are not entirely zeros.
        self.exponent_bits() == Self::kExponentBitMask && self.fraction_bits() != 0
    }
}

impl Double {
    // Returns true if and only if this number is at most kMaxUlps ULP's away
    // from rhs.  In particular, this function:
    //
    //   - returns false if either number is (or both are) NAN.
    //   - treats really large numbers as almost equal to infinity.
    //   - thinks +0.0 and -0.0 are 0 ULP's apart.
    #[inline]
    pub unsafe fn AlmostEquals(self, rhs: *const Self) -> bool {
        // The IEEE standard says that any comparison operation involving
        // a NAN must return false.
        if self.is_nan() || (*rhs).is_nan() {
            return false;
        }
        Self::DistanceBetweenSignAndMagnitudeNumbers(self.bits_, (*rhs).bits_) <= Self::kMaxUlps as usize
    }
}

impl Float {
    #[inline]
    pub unsafe fn AlmostEquals(self, rhs: *const Self) -> bool {
        // The IEEE standard says that any comparison operation involving
        // a NAN must return false.
        if self.is_nan() || (*rhs).is_nan() {
            return false;
        }
        Self::DistanceBetweenSignAndMagnitudeNumbers(self.bits_, (*rhs).bits_) <= Self::kMaxUlps
    }
}

impl Double {
    // Converts an integer from the sign-and-magnitude representation to
    // the biased representation.  More precisely, let N be 2 to the
    // power of (kBitCount - 1), an integer x is represented by the
    // unsigned number x + N.
    //
    // For instance,
    //
    //   -N + 1 (the most negative number representable using
    //          sign-and-magnitude) is represented by 1;
    //   0      is represented by N; and
    //   N - 1  (the biggest number representable using
    //          sign-and-magnitude) is represented by 2N - 1.
    //
    // Read https://en.wikipedia.org/wiki/Signed_number_representations
    // for more details on signed number representations.
    #[inline]
    pub unsafe fn SignAndMagnitudeToBiased(sam: usize) -> usize {
        if (Self::kSignBitMask & sam) != 0 {
            // sam represents a negative number.
            (!sam).wrapping_add(1)
        } else {
            // sam represents a positive number.
            Self::kSignBitMask | sam
        }
    }
}

impl Float {
    #[inline]
    pub unsafe fn SignAndMagnitudeToBiased(sam: u32) -> u32 {
        if (Self::kSignBitMask & sam) != 0 {
            // sam represents a negative number.
            (!sam).wrapping_add(1)
        } else {
            // sam represents a positive number.
            Self::kSignBitMask | sam
        }
    }
}

impl Double {
    // Given two numbers in the sign-and-magnitude representation,
    // returns the distance between them as an unsigned number.
    #[inline]
    pub unsafe fn DistanceBetweenSignAndMagnitudeNumbers(sam1: usize, sam2: usize) -> usize {
        let biased1 = Self::SignAndMagnitudeToBiased(sam1);
        let biased2 = Self::SignAndMagnitudeToBiased(sam2);
        if biased1 >= biased2 { biased1.wrapping_sub(biased2) } else { biased2.wrapping_sub(biased1) }
    }
}

impl Float {
    #[inline]
    pub unsafe fn DistanceBetweenSignAndMagnitudeNumbers(sam1: u32, sam2: u32) -> u32 {
        let biased1 = Self::SignAndMagnitudeToBiased(sam1);
        let biased2 = Self::SignAndMagnitudeToBiased(sam2);
        if biased1 >= biased2 { biased1.wrapping_sub(biased2) } else { biased2.wrapping_sub(biased1) }
    }
}

pub static TypeIdHelper_IncrementalMarkingScheduleTest_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_Test_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_FailureTest_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_WasmCapiCallbacksTest_dummy_: rt::Global<bool> = rt::Global::new(false);

pub static TypeIdHelper_WasmCapiTest_dummy_: rt::Global<bool> = rt::Global::new(false);

// GetTypeId<T>() returns the ID of type T.  Different values will be
// returned for different types.  Calling the function twice with the
// same type argument is guaranteed to return the same ID.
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

// Defines the abstract factory interface that creates instances
// of a Test object.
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

    pub unsafe fn CreateTest_by_pointer(p0: *mut Self) -> *mut Test {
        ((**(p0 as *const *const TestFactoryBase_vtable)).CreateTest)(p0)
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TestFactoryBase_VTABLE.0.0.slots as *const rt::Table } }
}

// This class provides implementation of TestFactoryBase interface.
// It is used in TEST and TEST_F macros.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_4ff3 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_4ff3_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_4ff3),
    pub delete: unsafe fn(*mut TestFactoryImpl_4ff3),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_4ff3) -> *mut Test,
}

pub static TestFactoryImpl_4ff3_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_4ff3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_4ff3_vtable {
            destroy: TestFactoryImpl_4ff3::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_4ff3::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_4ff3::CreateTest,
        },
    },));

impl TestFactoryImpl_4ff3 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_4ff3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_8b6b {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_8b6b_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_8b6b),
    pub delete: unsafe fn(*mut TestFactoryImpl_8b6b),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_8b6b) -> *mut Test,
}

pub static TestFactoryImpl_8b6b_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_8b6b_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_8b6b_vtable {
            destroy: TestFactoryImpl_8b6b::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_8b6b::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_8b6b::CreateTest,
        },
    },));

impl TestFactoryImpl_8b6b {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_8b6b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ActiveSystemPagesTest_Add_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ActiveSystemPagesTest_Add_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test) -> *mut Test,
}

pub static TestFactoryImpl_ActiveSystemPagesTest_Add_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_ActiveSystemPagesTest_Add_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_ActiveSystemPagesTest_Add_Test_vtable {
        destroy: TestFactoryImpl_ActiveSystemPagesTest_Add_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_ActiveSystemPagesTest_Add_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_ActiveSystemPagesTest_Add_Test::CreateTest,
    },
},));

impl TestFactoryImpl_ActiveSystemPagesTest_Add_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_ActiveSystemPagesTest_Add_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ActiveSystemPagesTest_Clear_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test) -> *mut Test,
}

pub static TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_vtable {
        destroy: TestFactoryImpl_ActiveSystemPagesTest_Clear_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_ActiveSystemPagesTest_Clear_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_ActiveSystemPagesTest_Clear_Test::CreateTest,
    },
},));

impl TestFactoryImpl_ActiveSystemPagesTest_Clear_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_7d32 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_7d32_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_7d32),
    pub delete: unsafe fn(*mut TestFactoryImpl_7d32),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_7d32) -> *mut Test,
}

pub static TestFactoryImpl_7d32_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_7d32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_7d32_vtable {
            destroy: TestFactoryImpl_7d32::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_7d32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_7d32::CreateTest,
        },
    },));

impl TestFactoryImpl_7d32 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_7d32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_be43 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_be43_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_be43),
    pub delete: unsafe fn(*mut TestFactoryImpl_be43),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_be43) -> *mut Test,
}

pub static TestFactoryImpl_be43_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_be43_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_be43_vtable {
            destroy: TestFactoryImpl_be43::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_be43::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_be43::CreateTest,
        },
    },));

impl TestFactoryImpl_be43 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_be43_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_d71e {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_d71e_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_d71e),
    pub delete: unsafe fn(*mut TestFactoryImpl_d71e),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_d71e) -> *mut Test,
}

pub static TestFactoryImpl_d71e_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_d71e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_d71e_vtable {
            destroy: TestFactoryImpl_d71e::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_d71e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_d71e::CreateTest,
        },
    },));

impl TestFactoryImpl_d71e {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_d71e_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_61ba {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_61ba_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_61ba),
    pub delete: unsafe fn(*mut TestFactoryImpl_61ba),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_61ba) -> *mut Test,
}

pub static TestFactoryImpl_61ba_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_61ba_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_61ba_vtable {
            destroy: TestFactoryImpl_61ba::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_61ba::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_61ba::CreateTest,
        },
    },));

impl TestFactoryImpl_61ba {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_61ba_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_96d0 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_96d0_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_96d0),
    pub delete: unsafe fn(*mut TestFactoryImpl_96d0),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_96d0) -> *mut Test,
}

pub static TestFactoryImpl_96d0_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_96d0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_96d0_vtable {
            destroy: TestFactoryImpl_96d0::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_96d0::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_96d0::CreateTest,
        },
    },));

impl TestFactoryImpl_96d0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_96d0_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BasicSlotSet_Iterate_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BasicSlotSet_Iterate_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_Iterate_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_Iterate_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_Iterate_Test) -> *mut Test,
}

pub static TestFactoryImpl_BasicSlotSet_Iterate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_BasicSlotSet_Iterate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_BasicSlotSet_Iterate_Test_vtable {
        destroy: TestFactoryImpl_BasicSlotSet_Iterate_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_BasicSlotSet_Iterate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_BasicSlotSet_Iterate_Test::CreateTest,
    },
},));

impl TestFactoryImpl_BasicSlotSet_Iterate_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_BasicSlotSet_Iterate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BasicSlotSet_RemoveRange_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BasicSlotSet_RemoveRange_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test) -> *mut Test,
}

pub static TestFactoryImpl_BasicSlotSet_RemoveRange_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_BasicSlotSet_RemoveRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_BasicSlotSet_RemoveRange_Test_vtable {
        destroy: TestFactoryImpl_BasicSlotSet_RemoveRange_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_BasicSlotSet_RemoveRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_BasicSlotSet_RemoveRange_Test::CreateTest,
    },
},));

impl TestFactoryImpl_BasicSlotSet_RemoveRange_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_BasicSlotSet_RemoveRange_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BasicSlotSet_Remove_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BasicSlotSet_Remove_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_Remove_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_Remove_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_BasicSlotSet_Remove_Test) -> *mut Test,
}

pub static TestFactoryImpl_BasicSlotSet_Remove_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_BasicSlotSet_Remove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_BasicSlotSet_Remove_Test_vtable {
        destroy: TestFactoryImpl_BasicSlotSet_Remove_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_BasicSlotSet_Remove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_BasicSlotSet_Remove_Test::CreateTest,
    },
},));

impl TestFactoryImpl_BasicSlotSet_Remove_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_BasicSlotSet_Remove_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BytesAndDurationTest_Clear_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BytesAndDurationTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_BytesAndDurationTest_Clear_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_BytesAndDurationTest_Clear_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_BytesAndDurationTest_Clear_Test) -> *mut Test,
}

pub static TestFactoryImpl_BytesAndDurationTest_Clear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_BytesAndDurationTest_Clear_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_BytesAndDurationTest_Clear_Test_vtable {
        destroy: TestFactoryImpl_BytesAndDurationTest_Clear_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_BytesAndDurationTest_Clear_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_BytesAndDurationTest_Clear_Test::CreateTest,
    },
},));

impl TestFactoryImpl_BytesAndDurationTest_Clear_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_BytesAndDurationTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BytesAndDurationTest_Empty_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_BytesAndDurationTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_BytesAndDurationTest_Empty_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_BytesAndDurationTest_Empty_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_BytesAndDurationTest_Empty_Test) -> *mut Test,
}

pub static TestFactoryImpl_BytesAndDurationTest_Empty_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_BytesAndDurationTest_Empty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_BytesAndDurationTest_Empty_Test_vtable {
        destroy: TestFactoryImpl_BytesAndDurationTest_Empty_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_BytesAndDurationTest_Empty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_BytesAndDurationTest_Empty_Test::CreateTest,
    },
},));

impl TestFactoryImpl_BytesAndDurationTest_Empty_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_BytesAndDurationTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_927a {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_927a_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_927a),
    pub delete: unsafe fn(*mut TestFactoryImpl_927a),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_927a) -> *mut Test,
}

pub static TestFactoryImpl_927a_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_927a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_927a_vtable {
            destroy: TestFactoryImpl_927a::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_927a::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_927a::CreateTest,
        },
    },));

impl TestFactoryImpl_927a {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_927a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_3545 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_3545_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_3545),
    pub delete: unsafe fn(*mut TestFactoryImpl_3545),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_3545) -> *mut Test,
}

pub static TestFactoryImpl_3545_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_3545_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_3545_vtable {
            destroy: TestFactoryImpl_3545::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_3545::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_3545::CreateTest,
        },
    },));

impl TestFactoryImpl_3545 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_3545_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_9acf {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_9acf_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_9acf),
    pub delete: unsafe fn(*mut TestFactoryImpl_9acf),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_9acf) -> *mut Test,
}

pub static TestFactoryImpl_9acf_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_9acf_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_9acf_vtable {
            destroy: TestFactoryImpl_9acf::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_9acf::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_9acf::CreateTest,
        },
    },));

impl TestFactoryImpl_9acf {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_9acf_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_3408 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_3408_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_3408),
    pub delete: unsafe fn(*mut TestFactoryImpl_3408),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_3408) -> *mut Test,
}

pub static TestFactoryImpl_3408_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_3408_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_3408_vtable {
            destroy: TestFactoryImpl_3408::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_3408::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_3408::CreateTest,
        },
    },));

impl TestFactoryImpl_3408 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_3408_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_f50f {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_f50f_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_f50f),
    pub delete: unsafe fn(*mut TestFactoryImpl_f50f),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_f50f) -> *mut Test,
}

pub static TestFactoryImpl_f50f_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_f50f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_f50f_vtable {
            destroy: TestFactoryImpl_f50f::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_f50f::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_f50f::CreateTest,
        },
    },));

impl TestFactoryImpl_f50f {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_f50f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ec56 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ec56_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_ec56),
    pub delete: unsafe fn(*mut TestFactoryImpl_ec56),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_ec56) -> *mut Test,
}

pub static TestFactoryImpl_ec56_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_ec56_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_ec56_vtable {
            destroy: TestFactoryImpl_ec56::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_ec56::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_ec56::CreateTest,
        },
    },));

impl TestFactoryImpl_ec56 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_ec56_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_89d2 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_89d2_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_89d2),
    pub delete: unsafe fn(*mut TestFactoryImpl_89d2),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_89d2) -> *mut Test,
}

pub static TestFactoryImpl_89d2_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_89d2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_89d2_vtable {
            destroy: TestFactoryImpl_89d2::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_89d2::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_89d2::CreateTest,
        },
    },));

impl TestFactoryImpl_89d2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_89d2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_bfb5 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_bfb5_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_bfb5),
    pub delete: unsafe fn(*mut TestFactoryImpl_bfb5),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_bfb5) -> *mut Test,
}

pub static TestFactoryImpl_bfb5_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_bfb5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_bfb5_vtable {
            destroy: TestFactoryImpl_bfb5::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_bfb5::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_bfb5::CreateTest,
        },
    },));

impl TestFactoryImpl_bfb5 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_bfb5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_c29c {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_c29c_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_c29c),
    pub delete: unsafe fn(*mut TestFactoryImpl_c29c),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_c29c) -> *mut Test,
}

pub static TestFactoryImpl_c29c_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_c29c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_c29c_vtable {
            destroy: TestFactoryImpl_c29c::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_c29c::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_c29c::CreateTest,
        },
    },));

impl TestFactoryImpl_c29c {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_c29c_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_a449 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_a449_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_a449),
    pub delete: unsafe fn(*mut TestFactoryImpl_a449),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_a449) -> *mut Test,
}

pub static TestFactoryImpl_a449_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_a449_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_a449_vtable {
            destroy: TestFactoryImpl_a449::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_a449::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_a449::CreateTest,
        },
    },));

impl TestFactoryImpl_a449 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_a449_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ac96 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ac96_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_ac96),
    pub delete: unsafe fn(*mut TestFactoryImpl_ac96),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_ac96) -> *mut Test,
}

pub static TestFactoryImpl_ac96_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_ac96_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_ac96_vtable {
            destroy: TestFactoryImpl_ac96::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_ac96::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_ac96::CreateTest,
        },
    },));

impl TestFactoryImpl_ac96 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_ac96_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_fa16 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_fa16_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_fa16),
    pub delete: unsafe fn(*mut TestFactoryImpl_fa16),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_fa16) -> *mut Test,
}

pub static TestFactoryImpl_fa16_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_fa16_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_fa16_vtable {
            destroy: TestFactoryImpl_fa16::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_fa16::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_fa16::CreateTest,
        },
    },));

impl TestFactoryImpl_fa16 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_fa16_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_feda {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_feda_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_feda),
    pub delete: unsafe fn(*mut TestFactoryImpl_feda),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_feda) -> *mut Test,
}

pub static TestFactoryImpl_feda_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_feda_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_feda_vtable {
            destroy: TestFactoryImpl_feda::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_feda::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_feda::CreateTest,
        },
    },));

impl TestFactoryImpl_feda {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_feda_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_bcf7 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_bcf7_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_bcf7),
    pub delete: unsafe fn(*mut TestFactoryImpl_bcf7),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_bcf7) -> *mut Test,
}

pub static TestFactoryImpl_bcf7_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_bcf7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_bcf7_vtable {
            destroy: TestFactoryImpl_bcf7::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_bcf7::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_bcf7::CreateTest,
        },
    },));

impl TestFactoryImpl_bcf7 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_bcf7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_7802 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_7802_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_7802),
    pub delete: unsafe fn(*mut TestFactoryImpl_7802),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_7802) -> *mut Test,
}

pub static TestFactoryImpl_7802_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_7802_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_7802_vtable {
            destroy: TestFactoryImpl_7802::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_7802::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_7802::CreateTest,
        },
    },));

impl TestFactoryImpl_7802 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_7802_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_d7f3 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_d7f3_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_d7f3),
    pub delete: unsafe fn(*mut TestFactoryImpl_d7f3),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_d7f3) -> *mut Test,
}

pub static TestFactoryImpl_d7f3_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_d7f3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_d7f3_vtable {
            destroy: TestFactoryImpl_d7f3::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_d7f3::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_d7f3::CreateTest,
        },
    },));

impl TestFactoryImpl_d7f3 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_d7f3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_Clear_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_Clear_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_Clear_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_Clear_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_Clear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_Clear_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_Clear_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_Clear_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_Clear_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_Clear_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_Clear_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_CreateEmpty_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_CreateEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_CreateEmpty_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_CreateEmpty_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_CreateEmpty_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_CreateEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_CreateEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_CreateEmpty_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_CreateEmpty_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_CreateEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_CreateEmpty_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_CreateEmpty_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_CreateEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_a4d7 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_a4d7_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_a4d7),
    pub delete: unsafe fn(*mut TestFactoryImpl_a4d7),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_a4d7) -> *mut Test,
}

pub static TestFactoryImpl_a4d7_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_a4d7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_a4d7_vtable {
            destroy: TestFactoryImpl_a4d7::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_a4d7::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_a4d7::CreateTest,
        },
    },));

impl TestFactoryImpl_a4d7 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_a4d7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_99f2 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_99f2_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_99f2),
    pub delete: unsafe fn(*mut TestFactoryImpl_99f2),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_99f2) -> *mut Test,
}

pub static TestFactoryImpl_99f2_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_99f2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_99f2_vtable {
            destroy: TestFactoryImpl_99f2::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_99f2::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_99f2::CreateTest,
        },
    },));

impl TestFactoryImpl_99f2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_99f2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_c7c9 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_c7c9_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_c7c9),
    pub delete: unsafe fn(*mut TestFactoryImpl_c7c9),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_c7c9) -> *mut Test,
}

pub static TestFactoryImpl_c7c9_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_c7c9_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_c7c9_vtable {
            destroy: TestFactoryImpl_c7c9::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_c7c9::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_c7c9::CreateTest,
        },
    },));

impl TestFactoryImpl_c7c9 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_c7c9_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_GlobalUpdate_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_GlobalUpdate_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_GlobalUpdate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_GlobalUpdate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_GlobalUpdate_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_GlobalUpdate_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_GlobalUpdate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_GlobalUpdate_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_GlobalUpdate_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_GlobalUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_LocalClear_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_LocalClear_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_LocalClear_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_LocalClear_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_LocalClear_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_LocalClear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_LocalClear_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_LocalClear_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_LocalClear_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_LocalClear_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_LocalClear_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_LocalClear_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_LocalClear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_LocalPushPop_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_LocalPushPop_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_LocalPushPop_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_LocalPushPop_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_LocalPushPop_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_LocalPushPop_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_LocalPushPop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_LocalPushPop_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_LocalPushPop_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_LocalPushPop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_LocalPushPop_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_LocalPushPop_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_LocalPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_047d {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_047d_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_047d),
    pub delete: unsafe fn(*mut TestFactoryImpl_047d),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_047d) -> *mut Test,
}

pub static TestFactoryImpl_047d_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_047d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_047d_vtable {
            destroy: TestFactoryImpl_047d::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_047d::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_047d::CreateTest,
        },
    },));

impl TestFactoryImpl_047d {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_047d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_c83a {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_c83a_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_c83a),
    pub delete: unsafe fn(*mut TestFactoryImpl_c83a),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_c83a) -> *mut Test,
}

pub static TestFactoryImpl_c83a_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_c83a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_c83a_vtable {
            destroy: TestFactoryImpl_c83a::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_c83a::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_c83a::CreateTest,
        },
    },));

impl TestFactoryImpl_c83a {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_c83a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_cc9b {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_cc9b_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_cc9b),
    pub delete: unsafe fn(*mut TestFactoryImpl_cc9b),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_cc9b) -> *mut Test,
}

pub static TestFactoryImpl_cc9b_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_cc9b_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_cc9b_vtable {
            destroy: TestFactoryImpl_cc9b::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_cc9b::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_cc9b::CreateTest,
        },
    },));

impl TestFactoryImpl_cc9b {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_cc9b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentClear_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentClear_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentClear_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentClear_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentClear_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentClear_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentClear_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentClear_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentClear_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentClear_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentClear_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentClear_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_SegmentClear_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentCreate_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentCreate_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentCreate_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentCreate_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentCreate_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentCreate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentCreate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentCreate_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentCreate_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentCreate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentCreate_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentCreate_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentCreate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentIsFull_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentIsFull_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentIsFull_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentIsFull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentIsFull_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentIsFull_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentIsFull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentIsFull_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentIsFull_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentIsFull_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentPushPop_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentPushPop_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentPushPop_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentPushPop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentPushPop_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentPushPop_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentPushPop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentPushPop_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentPushPop_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentPush_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentPush_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentPush_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentPush_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentPush_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentPush_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentPush_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentPush_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentPush_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentPush_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentPush_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentPush_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WorkListTest_SegmentPush_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_f6f7 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_f6f7_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_f6f7),
    pub delete: unsafe fn(*mut TestFactoryImpl_f6f7),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_f6f7) -> *mut Test,
}

pub static TestFactoryImpl_f6f7_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_f6f7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_f6f7_vtable {
            destroy: TestFactoryImpl_f6f7::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_f6f7::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_f6f7::CreateTest,
        },
    },));

impl TestFactoryImpl_f6f7 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_f6f7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentUpdate_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WorkListTest_SegmentUpdate_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test) -> *mut Test,
}

pub static TestFactoryImpl_WorkListTest_SegmentUpdate_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WorkListTest_SegmentUpdate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WorkListTest_SegmentUpdate_Test_vtable {
        destroy: TestFactoryImpl_WorkListTest_SegmentUpdate_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WorkListTest_SegmentUpdate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WorkListTest_SegmentUpdate_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WorkListTest_SegmentUpdate_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WorkListTest_SegmentUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_3ae7 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_3ae7_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_3ae7),
    pub delete: unsafe fn(*mut TestFactoryImpl_3ae7),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_3ae7) -> *mut Test,
}

pub static TestFactoryImpl_3ae7_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_3ae7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_3ae7_vtable {
            destroy: TestFactoryImpl_3ae7::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_3ae7::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_3ae7::CreateTest,
        },
    },));

impl TestFactoryImpl_3ae7 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_3ae7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiCallbacksTest_GC_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiCallbacksTest_GC_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiCallbacksTest_GC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiCallbacksTest_GC_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiCallbacksTest_GC_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ec47 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_ec47_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_ec47),
    pub delete: unsafe fn(*mut TestFactoryImpl_ec47),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_ec47) -> *mut Test,
}

pub static TestFactoryImpl_ec47_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_ec47_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_ec47_vtable {
            destroy: TestFactoryImpl_ec47::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_ec47::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_ec47::CreateTest,
        },
    },));

impl TestFactoryImpl_ec47 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_ec47_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_86bf {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_86bf_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_86bf),
    pub delete: unsafe fn(*mut TestFactoryImpl_86bf),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_86bf) -> *mut Test,
}

pub static TestFactoryImpl_86bf_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_86bf_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_86bf_vtable {
            destroy: TestFactoryImpl_86bf::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_86bf::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_86bf::CreateTest,
        },
    },));

impl TestFactoryImpl_86bf {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_86bf_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_4e96 {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_4e96_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_4e96),
    pub delete: unsafe fn(*mut TestFactoryImpl_4e96),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_4e96) -> *mut Test,
}

pub static TestFactoryImpl_4e96_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_4e96_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_4e96_vtable {
            destroy: TestFactoryImpl_4e96::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_4e96::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_4e96::CreateTest,
        },
    },));

impl TestFactoryImpl_4e96 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_4e96_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_01ab {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_01ab_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_01ab),
    pub delete: unsafe fn(*mut TestFactoryImpl_01ab),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_01ab) -> *mut Test,
}

pub static TestFactoryImpl_01ab_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_01ab_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_01ab_vtable {
            destroy: TestFactoryImpl_01ab::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_01ab::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_01ab::CreateTest,
        },
    },));

impl TestFactoryImpl_01ab {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_01ab_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Globals_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Globals_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Globals_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Globals_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Globals_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Globals_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Globals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Globals_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Globals_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Globals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Globals_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Globals_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Globals_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_HostRef_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_HostRef_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_HostRef_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_HostRef_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_HostRef_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_HostRef_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_HostRef_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_HostRef_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_HostRef_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_HostRef_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_HostRef_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_HostRef_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_HostRef_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_26dd {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_26dd_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_26dd),
    pub delete: unsafe fn(*mut TestFactoryImpl_26dd),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_26dd) -> *mut Test,
}

pub static TestFactoryImpl_26dd_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_26dd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_26dd_vtable {
            destroy: TestFactoryImpl_26dd::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_26dd::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_26dd::CreateTest,
        },
    },));

impl TestFactoryImpl_26dd {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_26dd_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Memory_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Memory_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Memory_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Memory_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Memory_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Memory_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Memory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Memory_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Memory_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Memory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Memory_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Memory_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Memory_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_MultiReturn_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_MultiReturn_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_MultiReturn_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_MultiReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_MultiReturn_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_MultiReturn_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_MultiReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_MultiReturn_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_MultiReturn_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_MultiReturn_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_a15a {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_a15a_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_a15a),
    pub delete: unsafe fn(*mut TestFactoryImpl_a15a),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_a15a) -> *mut Test,
}

pub static TestFactoryImpl_a15a_VTABLE: rt::Const<(rt::VTable<TestFactoryImpl_a15a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestFactoryImpl_a15a_vtable {
            destroy: TestFactoryImpl_a15a::dtor,
            delete: |p0| unsafe {
                TestFactoryImpl_a15a::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateTest: TestFactoryImpl_a15a::CreateTest,
        },
    },));

impl TestFactoryImpl_a15a {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_a15a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Recursion_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Recursion_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Recursion_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Recursion_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Recursion_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Recursion_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Recursion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Recursion_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Recursion_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Recursion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Recursion_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Recursion_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Recursion_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Reflect_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Reflect_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Reflect_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Reflect_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Reflect_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Reflect_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Reflect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Reflect_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Reflect_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Reflect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Reflect_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Reflect_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Reflect_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Regressions_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Regressions_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Regressions_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Regressions_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Regressions_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Regressions_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Regressions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Regressions_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Regressions_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Regressions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Regressions_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Regressions_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Regressions_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Serialize_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Serialize_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Serialize_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Serialize_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Serialize_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Serialize_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Serialize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Serialize_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Serialize_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Serialize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Serialize_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Serialize_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Serialize_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_StartupErrors_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_StartupErrors_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_StartupErrors_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_StartupErrors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_StartupErrors_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_StartupErrors_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_StartupErrors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_StartupErrors_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_StartupErrors_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr =
            &raw const TestFactoryImpl_WasmCapiTest_StartupErrors_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Table_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Table_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Table_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Table_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Table_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Table_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Table_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Table_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Table_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Table_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Table_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Table_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Table_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Threads_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Threads_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Threads_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Threads_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Threads_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Threads_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Threads_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Threads_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Threads_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Threads_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Threads_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Threads_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Threads_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Traps_Test {
    pub base: TestFactoryBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFactoryImpl_WasmCapiTest_Traps_Test_vtable {
    pub destroy: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Traps_Test),
    pub delete: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Traps_Test),
    pub CreateTest: unsafe fn(*mut TestFactoryImpl_WasmCapiTest_Traps_Test) -> *mut Test,
}

pub static TestFactoryImpl_WasmCapiTest_Traps_Test_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImpl_WasmCapiTest_Traps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImpl_WasmCapiTest_Traps_Test_vtable {
        destroy: TestFactoryImpl_WasmCapiTest_Traps_Test::dtor,
        delete: |p0| unsafe {
            TestFactoryImpl_WasmCapiTest_Traps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: TestFactoryImpl_WasmCapiTest_Traps_Test::CreateTest,
    },
},));

impl TestFactoryImpl_WasmCapiTest_Traps_Test {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestFactoryBase::new() };
        this.base.vptr = &raw const TestFactoryImpl_WasmCapiTest_Traps_Test_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestFactoryBase::dtor(this as *mut TestFactoryBase); }
}

impl TestFactoryImpl_4ff3 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_AddFullBitset_Test>())
            as *mut ActiveSystemPagesTest_AddFullBitset_Test;
        ActiveSystemPagesTest_AddFullBitset_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_8b6b {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_AddUnalignedRange_Test>())
            as *mut ActiveSystemPagesTest_AddUnalignedRange_Test;
        ActiveSystemPagesTest_AddUnalignedRange_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_ActiveSystemPagesTest_Add_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_Add_Test>()) as *mut ActiveSystemPagesTest_Add_Test;
        ActiveSystemPagesTest_Add_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_ActiveSystemPagesTest_Clear_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<ActiveSystemPagesTest_Clear_Test>()) as *mut ActiveSystemPagesTest_Clear_Test;
        ActiveSystemPagesTest_Clear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_7d32 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<ActiveSystemPagesTest_ReduceFullBitset_Test>())
            as *mut ActiveSystemPagesTest_ReduceFullBitset_Test;
        ActiveSystemPagesTest_ReduceFullBitset_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_be43 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<ActiveSystemPagesTest_Reduce_Test>()) as *mut ActiveSystemPagesTest_Reduce_Test;
        ActiveSystemPagesTest_Reduce_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_d71e {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_InsertAndLookup1_Test>())
            as *mut BasicSlotSet_InsertAndLookup1_Test;
        BasicSlotSet_InsertAndLookup1_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_61ba {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_InsertAndLookup2_Test>())
            as *mut BasicSlotSet_InsertAndLookup2_Test;
        BasicSlotSet_InsertAndLookup2_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_96d0 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_IterateFromHalfway_Test>())
            as *mut BasicSlotSet_IterateFromHalfway_Test;
        BasicSlotSet_IterateFromHalfway_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_BasicSlotSet_Iterate_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_Iterate_Test>()) as *mut BasicSlotSet_Iterate_Test;
        BasicSlotSet_Iterate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_BasicSlotSet_RemoveRange_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_RemoveRange_Test>()) as *mut BasicSlotSet_RemoveRange_Test;
        BasicSlotSet_RemoveRange_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_BasicSlotSet_Remove_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BasicSlotSet_Remove_Test>()) as *mut BasicSlotSet_Remove_Test;
        BasicSlotSet_Remove_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_BytesAndDurationTest_Clear_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<BytesAndDurationTest_Clear_Test>()) as *mut BytesAndDurationTest_Clear_Test;
        BytesAndDurationTest_Clear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_BytesAndDurationTest_Empty_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<BytesAndDurationTest_Empty_Test>()) as *mut BytesAndDurationTest_Empty_Test;
        BytesAndDurationTest_Empty_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_927a {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_InitialAsAverage_Test>())
            as *mut BytesAndDurationTest_InitialAsAverage_Test;
        BytesAndDurationTest_InitialAsAverage_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_3545 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_MakeBytesAndDuration_Test>())
            as *mut BytesAndDurationTest_MakeBytesAndDuration_Test;
        BytesAndDurationTest_MakeBytesAndDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_9acf {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_MaxSpeed_Test>())
            as *mut BytesAndDurationTest_MaxSpeed_Test;
        BytesAndDurationTest_MaxSpeed_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_3408 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_MinSpeed_Test>())
            as *mut BytesAndDurationTest_MinSpeed_Test;
        BytesAndDurationTest_MinSpeed_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_f50f {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_RingBufferAverage_Test>())
            as *mut BytesAndDurationTest_RingBufferAverage_Test;
        BytesAndDurationTest_RingBufferAverage_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_ec56 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<BytesAndDurationTest_SelectedDuration_Test>())
            as *mut BytesAndDurationTest_SelectedDuration_Test;
        BytesAndDurationTest_SelectedDuration_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_89d2 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<
            IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
        >())
            as *mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test;
        IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_bfb5 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test>())
                as *mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test;
        IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_c29c {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>())
            as *mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test;
        IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_a449 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>())
            as *mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test;
        IncrementalMarkingScheduleTest_EmptyStepDuration_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_ac96 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>())
            as *mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test;
        IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_fa16 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>())
            as *mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test;
        IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_feda {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test>())
            as *mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test;
        IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_bcf7 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test>())
                as *mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test;
        IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test::ctor(p_1);
        &raw mut (*p_1).base.base
    }
}

impl TestFactoryImpl_7802 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<SmoothedBytesAndDuration_Update_Test>())
            as *mut SmoothedBytesAndDuration_Update_Test;
        SmoothedBytesAndDuration_Update_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_d7f3 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<SmoothedBytesAndDuration_ZeroDelta_Test>())
            as *mut SmoothedBytesAndDuration_ZeroDelta_Test;
        SmoothedBytesAndDuration_ZeroDelta_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_Clear_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_Clear_Test>()) as *mut WorkListTest_Clear_Test;
        WorkListTest_Clear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_CreateEmpty_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_CreateEmpty_Test>()) as *mut WorkListTest_CreateEmpty_Test;
        WorkListTest_CreateEmpty_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_a4d7 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_FlushToGlobalPopSegment_Test>())
            as *mut WorkListTest_FlushToGlobalPopSegment_Test;
        WorkListTest_FlushToGlobalPopSegment_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_99f2 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_FlushToGlobalPushSegment_Test>())
            as *mut WorkListTest_FlushToGlobalPushSegment_Test;
        WorkListTest_FlushToGlobalPushSegment_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_c7c9 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_GlobalUpdateNull_Test>())
            as *mut WorkListTest_GlobalUpdateNull_Test;
        WorkListTest_GlobalUpdateNull_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_GlobalUpdate_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_GlobalUpdate_Test>()) as *mut WorkListTest_GlobalUpdate_Test;
        WorkListTest_GlobalUpdate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_LocalClear_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_LocalClear_Test>()) as *mut WorkListTest_LocalClear_Test;
        WorkListTest_LocalClear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_LocalPushPop_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_LocalPushPop_Test>()) as *mut WorkListTest_LocalPushPop_Test;
        WorkListTest_LocalPushPop_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_047d {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_LocalPushStaysPrivate_Test>())
            as *mut WorkListTest_LocalPushStaysPrivate_Test;
        WorkListTest_LocalPushStaysPrivate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_c83a {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_MergeGlobalPool_Test>()) as *mut WorkListTest_MergeGlobalPool_Test;
        WorkListTest_MergeGlobalPool_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_cc9b {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_MultipleSegmentsStolen_Test>())
            as *mut WorkListTest_MultipleSegmentsStolen_Test;
        WorkListTest_MultipleSegmentsStolen_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentClear_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SegmentClear_Test>()) as *mut WorkListTest_SegmentClear_Test;
        WorkListTest_SegmentClear_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentCreate_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentCreate_Test>()) as *mut WorkListTest_SegmentCreate_Test;
        WorkListTest_SegmentCreate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentIsEmpty_Test>()) as *mut WorkListTest_SegmentIsEmpty_Test;
        WorkListTest_SegmentIsEmpty_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentIsFull_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentIsFull_Test>()) as *mut WorkListTest_SegmentIsFull_Test;
        WorkListTest_SegmentIsFull_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentPushPop_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentPushPop_Test>()) as *mut WorkListTest_SegmentPushPop_Test;
        WorkListTest_SegmentPushPop_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentPush_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SegmentPush_Test>()) as *mut WorkListTest_SegmentPush_Test;
        WorkListTest_SegmentPush_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_f6f7 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SegmentUpdateFalse_Test>())
            as *mut WorkListTest_SegmentUpdateFalse_Test;
        WorkListTest_SegmentUpdateFalse_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WorkListTest_SegmentUpdate_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WorkListTest_SegmentUpdate_Test>()) as *mut WorkListTest_SegmentUpdate_Test;
        WorkListTest_SegmentUpdate_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_3ae7 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WorkListTest_SingleSegmentSteal_Test>())
            as *mut WorkListTest_SingleSegmentSteal_Test;
        WorkListTest_SingleSegmentSteal_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiCallbacksTest_GC_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiCallbacksTest_GC_Test>()) as *mut WasmCapiCallbacksTest_GC_Test;
        WasmCapiCallbacksTest_GC_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WasmCapiCallbacksTest_Trap_Test>()) as *mut WasmCapiCallbacksTest_Trap_Test;
        WasmCapiCallbacksTest_Trap_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_ec47 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_CapiFunctionLifetimes_Test>())
            as *mut WasmCapiTest_CapiFunctionLifetimes_Test;
        WasmCapiTest_CapiFunctionLifetimes_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_86bf {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>())
            as *mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test;
        WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_4e96 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_DirectCallCapiFunction_Test>())
            as *mut WasmCapiTest_DirectCallCapiFunction_Test;
        WasmCapiTest_DirectCallCapiFunction_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_01ab {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_FuncRefCallbackAndReturn_Test>())
            as *mut WasmCapiTest_FuncRefCallbackAndReturn_Test;
        WasmCapiTest_FuncRefCallbackAndReturn_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Globals_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Globals_Test>()) as *mut WasmCapiTest_Globals_Test;
        WasmCapiTest_Globals_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_HostRef_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_HostRef_Test>()) as *mut WasmCapiTest_HostRef_Test;
        WasmCapiTest_HostRef_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_26dd {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_InstanceFinalization_Test>())
            as *mut WasmCapiTest_InstanceFinalization_Test;
        WasmCapiTest_InstanceFinalization_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Memory_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Memory_Test>()) as *mut WasmCapiTest_Memory_Test;
        WasmCapiTest_Memory_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_MultiReturn_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_MultiReturn_Test>()) as *mut WasmCapiTest_MultiReturn_Test;
        WasmCapiTest_MultiReturn_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_a15a {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_MultiStoresOneThread_Test>())
            as *mut WasmCapiTest_MultiStoresOneThread_Test;
        WasmCapiTest_MultiStoresOneThread_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Recursion_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Recursion_Test>()) as *mut WasmCapiTest_Recursion_Test;
        WasmCapiTest_Recursion_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Reflect_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Reflect_Test>()) as *mut WasmCapiTest_Reflect_Test;
        WasmCapiTest_Reflect_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Regressions_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Regressions_Test>()) as *mut WasmCapiTest_Regressions_Test;
        WasmCapiTest_Regressions_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Serialize_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Serialize_Test>()) as *mut WasmCapiTest_Serialize_Test;
        WasmCapiTest_Serialize_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_StartupErrors_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 =
            rt::operator_new(size_of::<WasmCapiTest_StartupErrors_Test>()) as *mut WasmCapiTest_StartupErrors_Test;
        WasmCapiTest_StartupErrors_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Table_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Table_Test>()) as *mut WasmCapiTest_Table_Test;
        WasmCapiTest_Table_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Threads_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Threads_Test>()) as *mut WasmCapiTest_Threads_Test;
        WasmCapiTest_Threads_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

impl TestFactoryImpl_WasmCapiTest_Traps_Test {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        let p_1 = rt::operator_new(size_of::<WasmCapiTest_Traps_Test>()) as *mut WasmCapiTest_Traps_Test;
        WasmCapiTest_Traps_Test::ctor(p_1);
        p_1 as *mut Test
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLocation {
    pub file: string,
    pub line: i32,
}

impl rt::Destroy for CodeLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeLocation) { CodeLocation::dtor(this) }
}

impl CodeLocation {
    #[inline]
    pub unsafe fn internal_ctor_CodeLocation_ref_6ea72(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).file, &raw const (*p1).file);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn internal_ctor_CodeLocation_ref_1344c(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).file, &raw mut (*p1).file);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).file); }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, a_file: *mut string, a_line: i32) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).file, a_file);
        (*this).line = a_line;
    }
}

#[inline]
pub unsafe fn GetNotDefaultOrNull(a: Option<unsafe fn()>, def: Option<unsafe fn()>) -> Option<unsafe fn()> {
    if rt::fn_address(a) == rt::fn_address(def) { None } else { a }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver_IncrementalMarkingScheduleTest {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver_FailureTest {
    pub base: FailureTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver_WasmCapiCallbacksTest {
    pub base: WasmCapiCallbacksTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuiteApiResolver_WasmCapiTest {
    pub base: WasmCapiTest,
}

impl SuiteApiResolver_IncrementalMarkingScheduleTest {
    #[inline]
    pub unsafe fn GetSetUpCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_Test {
    #[inline]
    pub unsafe fn GetSetUpCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_FailureTest {
    #[inline]
    pub unsafe fn GetSetUpCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_WasmCapiCallbacksTest {
    #[inline]
    pub unsafe fn GetSetUpCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_WasmCapiTest {
    #[inline]
    pub unsafe fn GetSetUpCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_IncrementalMarkingScheduleTest {
    #[inline]
    pub unsafe fn GetTearDownCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_Test {
    #[inline]
    pub unsafe fn GetTearDownCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_FailureTest {
    #[inline]
    pub unsafe fn GetTearDownCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_WasmCapiCallbacksTest {
    #[inline]
    pub unsafe fn GetTearDownCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

impl SuiteApiResolver_WasmCapiTest {
    #[inline]
    pub unsafe fn GetTearDownCaseOrSuite(filename: *const i8, line_num: i32) -> Option<unsafe fn()> {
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
}

// State of the definition of a type-parameterized test suite.
// Uses an intrusive linked list of caller-allocated POD RegisteredTest nodes
// rather than an STL container.
// REQUIRES: TypedTestSuitePState must be constexpr-constructible and trivially
// destructible so that namespace-scope static instances defined by
// TYPED_TEST_SUITE_P avoid -Wglobal-constructors and -Wexit-time-destructors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedTestSuitePState {
    pub registered_: bool,
    pub registered_tests_: *mut TypedTestSuitePState_RegisteredTest,
}

// Caller-owned POD node linked into registered_tests_; must outlive this
// TypedTestSuitePState instance.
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
    pub unsafe fn TestExists(self, test_name: *const string) -> bool { !self.FindTest(test_name).is_null() }

    #[inline]
    pub unsafe fn FindTest(self, test_name: *const string) -> *const TypedTestSuitePState_RegisteredTest {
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

// Skips to the first non-space char after the first comma in 'str';
// returns NULL if no comma is found in 'str'.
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

// Returns the prefix of 'str' before the first comma in it; returns
// the entire string if it contains no comma.
#[inline]
pub unsafe fn GetPrefixUntilComma(ret: *mut string, str_: *const i8) {
    let comma = strchr_i8_ptr_i32_83a14(str_, b',' as i32);
    if comma.is_null() {
        string::ctor_0(ret, str_, rt::zeroed!(allocator_i8));
    } else {
        string::ctor_const_i8_ptr_0(ret, str_, comma, rt::zeroed!(allocator_i8));
    }
}

// The default argument to the template below for the case when the user does
// not provide a name generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultNameGenerator {
    pub _empty: u8,
}

// Always returns false.
#[inline]
pub unsafe fn AlwaysFalse() -> bool { !AlwaysTrue() }

// A simple Linear Congruential Generator for generating random
// numbers with a uniform distribution.  Unlike rand() and srand(), it
// doesn't use global state (and therefore can't interfere with user
// code).  Unlike rand_r(), it's portable.  An LCG isn't very random,
// but it's good enough for our purposes.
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

// The relation between an NativeArray object (see below) and the
// native array it represents.
// We use 2 different structs to allow non-copyable types to be used, as long
// as RelationToSourceReference() is passed.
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
